//! Throwaway: why the settled world has fewer A players once every match is played. Never merged.
//! ARM=control SCOPE=followed SEED=1 SEASONS=20 cargo test --release -p season-harness --test zz_band_1680 -- --ignored --nocapture

use std::collections::{BTreeMap, HashMap, HashSet};

use domain::age::age_on_or_unknown;
use domain::stats::StatsState;
use domain::team::{TrainingFocus, TrainingIntensity};
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::Game;
use ofm_core::player_tier::{PlayerTier, player_tier};
use ofm_core::training_probe::{self, Kickoff, Measurements, PlayerSeason};
use season_harness::ageing::{Snapshot, snapshot_of};
use season_harness::distribution::{SENIOR_MIN_AGE, distribution_report};
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::{Scope, WorldSpec};

fn tier(ovr: u8) -> &'static str {
    match player_tier(ovr) {
        PlayerTier::S => "S",
        PlayerTier::A => "A",
        PlayerTier::B => "B",
        PlayerTier::Rest => "rest",
    }
}

fn age_band(age: i32) -> &'static str {
    match age {
        ..=20 => "u21",
        21..=24 => "21-24",
        25..=28 => "25-28",
        29..=32 => "29-32",
        33..=35 => "33-35",
        _ => "36+",
    }
}

struct Before {
    ovr: u8,
    age: i32,
    club: Option<String>,
}

#[derive(Default)]
struct WeekRun {
    last: Option<chrono::NaiveDate>,
    weekly: bool,
}

impl WeekRun {
    fn next_match(&mut self, date: chrono::NaiveDate) -> bool {
        let weekly = self
            .last
            .replace(date)
            .is_some_and(|last| (date - last).num_days() == 7);
        let settled = weekly && self.weekly;
        self.weekly = weekly;
        settled
    }
}

fn mean(sum: u64, count: u64) -> f64 {
    // Empty groups must be distinguishable from zero injuries or zero growth.
    sum as f64 / count as f64
}

#[derive(Default)]
struct Readiness {
    levels: Vec<u8>,
    sum: u64,
    under70: u64,
    settled: Vec<f64>,
}

impl Readiness {
    fn add(&mut self, levels: &[u8], settled: bool) {
        let sum = levels.iter().copied().map(u64::from).sum::<u64>();
        self.levels.extend_from_slice(levels);
        self.sum += sum;
        self.under70 += levels.iter().filter(|&&level| level < 70).count() as u64;
        if settled && levels.len() == 11 {
            self.settled.push(mean(sum, 11));
        }
    }

    fn p10(&mut self) -> f64 {
        if self.levels.is_empty() {
            return f64::NAN;
        }
        let rank = (self.levels.len() - 1) / 10;
        f64::from(*self.levels.select_nth_unstable(rank).1)
    }

    fn fields(&mut self, prefix: &str) -> String {
        let n = self.levels.len() as u64;
        let weeks = self.settled.len();
        let worst = self
            .settled
            .iter()
            .copied()
            .reduce(f64::min)
            .unwrap_or(f64::NAN);
        let low = self.settled.iter().filter(|&&level| level <= 80.0).count();
        format!(
            "{prefix}_n={n} {prefix}_mean={:.3} {prefix}_p10={} {prefix}_under70={:.3}% {prefix}_weeks={weeks} {prefix}_weekly_min={worst:.3} {prefix}_weekly_le80={low}",
            mean(self.sum, n),
            self.p10(),
            100.0 * mean(self.under70, n)
        )
    }
}

#[derive(Default)]
struct Lineups {
    actual: Readiness,
    first: Readiness,
    ovr: u64,
    games: u64,
    injuries: u64,
    clubs: u64,
}

impl Lineups {
    fn club(&mut self, games: &[Kickoff], injuries: u32) {
        self.clubs += 1;
        self.injuries += u64::from(injuries);
        let mut run = WeekRun::default();
        for game in games {
            let settled = run.next_match(game.date);
            self.games += 1;
            self.ovr += u64::from(game.ovr_sum);
            self.actual.add(&game.actual, settled);
            self.first.add(&game.first_choice, settled);
        }
    }

    fn print(&mut self, season: u32, scope: &str) {
        println!(
            "D {season} kickoff {scope} clubs={} sides={} injuries={} injuries_per_club={:.3} xi_ovr={:.3} {} {}",
            self.clubs,
            self.games,
            self.injuries,
            mean(self.injuries, self.clubs),
            mean(self.ovr, self.actual.levels.len() as u64),
            self.actual.fields("xi"),
            self.first.fields("first")
        );
    }
}

#[derive(Default)]
struct Results {
    games: u64,
    goals: u64,
    draws: u64,
}

impl Results {
    fn add(&mut self, a: u8, b: u8) {
        self.games += 1;
        self.goals += u64::from(a) + u64::from(b);
        self.draws += u64::from(a == b);
    }

    fn print(&self, season: u32, scope: &str) {
        println!(
            "D {season} scores scope={scope} matches={} goals_per_match={:.4} draws={} draw_share={:.3}%",
            self.games,
            mean(self.goals, self.games),
            self.draws,
            100.0 * mean(self.draws, self.games)
        );
    }
}

#[derive(Default)]
struct Health {
    days: u64,
    injured: u64,
    tired: u64,
    fitness: u64,
}

impl Health {
    fn add(&mut self, player: &domain::player::Player) {
        self.days += 1;
        self.injured += u64::from(player.injury.is_some());
        self.tired += u64::from(player.injury.is_none() && player.condition < 40);
        self.fitness += u64::from(player.fitness);
    }

    fn print(&self, season: u32, scope: &str) {
        println!(
            "D {season} health scope={scope} days={} injured={:.3}% below40={:.3}% fitness={:.3}",
            self.days,
            100.0 * mean(self.injured, self.days),
            100.0 * mean(self.tired, self.days),
            mean(self.fitness, self.days)
        );
    }
}

fn regular(starts: u32, matches: u32) -> bool {
    matches > 0 && starts * 2 >= matches
}

fn print_rosters(game: &Game, season: u32, user: &str) {
    let on = game.clock.current_date.date_naive();
    for scope in ["ai", "user"] {
        let (mut n, mut sum, mut a, mut s) = (0u64, 0u64, 0u64, 0u64);
        for player in &game.players {
            let Some(club) = player.team_id.as_deref() else {
                continue;
            };
            if player.retired
                || (club == user) != (scope == "user")
                || age_on_or_unknown(on, &player.date_of_birth) < SENIOR_MIN_AGE
            {
                continue;
            }
            n += 1;
            sum += u64::from(player.ovr);
            a += u64::from(player_tier(player.ovr) == PlayerTier::A);
            s += u64::from(player_tier(player.ovr) == PlayerTier::S);
        }
        println!(
            "D {season} roster scope={scope} seniors={n} mean={:.3} S={s} A={a}",
            mean(sum, n)
        );
    }
}

#[derive(Default)]
struct Growth {
    count: u64,
    starts: u64,
    sessions: u64,
    high: u64,
    training: i64,
    loans: i64,
    aging: i64,
    net: i64,
}

impl Growth {
    fn add(&mut self, row: &PlayerSeason, opening: u8, before: u8) {
        self.count += 1;
        self.starts += u64::from(row.starts);
        self.sessions += u64::from(row.sessions);
        self.high += u64::from(row.high);
        self.training += i64::from(row.training);
        self.loans += i64::from(row.loans);
        self.aging += i64::from(row.aging);
        self.net += i64::from(before) - i64::from(opening) + i64::from(row.aging);
    }

    fn print(&self, season: u32, scope: &str, age: &str, role: &str) {
        let n = self.count as f64;
        println!(
            "D {season} growth scope={scope} age={age} role={role} players={} starts={:.2} sessions={:.2} high={:.2} training={:.4} loans={:.4} rollover={:.4} net={:.4}",
            self.count,
            self.starts as f64 / n,
            self.sessions as f64 / n,
            self.high as f64 / n,
            self.training as f64 / n,
            self.loans as f64 / n,
            self.aging as f64 / n,
            self.net as f64 / n
        );
    }
}

#[derive(Default)]
struct Probe {
    user: String,
    opening: Snapshot,
    same_club: HashMap<String, String>,
    before: HashMap<String, Before>,
    all: Health,
    ai: Health,
    managed: Health,
    results: Results,
    ai_games: Results,
    user_games: Results,
    /// The plan of every AI club on every day: High, Medium, Low or a recovery focus.
    plans: BTreeMap<&'static str, u64>,
    /// Matches in the player's own season figures at the rollover, by age band.
    appearances: BTreeMap<&'static str, (u64, u64)>,
}

impl Probe {
    fn opening(game: &Game) -> Self {
        training_probe::start_season();
        Self {
            user: game
                .manager
                .team_id
                .clone()
                .expect("the harness manages a club"),
            opening: snapshot_of(game),
            same_club: game
                .players
                .iter()
                .filter(|p| !p.retired)
                .filter_map(|p| Some((p.id.clone(), p.team_id.clone()?)))
                .collect(),
            ..Self::default()
        }
    }

    fn print_growth(&self, season: u32, data: &Measurements) {
        let mut groups = BTreeMap::new();
        for (id, was) in &self.before {
            let Some(&(opening, age)) = self.opening.get(id) else {
                continue;
            };
            let row = &data.players[id];
            let scope = match &was.club {
                Some(club) if club == &self.user => "user",
                Some(_) => "ai",
                None => "free",
            };
            let role = if regular(row.starts, row.matches) {
                "regular"
            } else {
                "other"
            };
            // Transfers mix training under different managers. Keep a comparable subset too.
            let stable = self.same_club.get(id).map(|club| {
                if club == &self.user {
                    "user_stayed"
                } else {
                    "ai_stayed"
                }
            });
            for group in ["world", scope].into_iter().chain(stable) {
                groups
                    .entry((group, age_band(age), role))
                    .or_insert_with(Growth::default)
                    .add(row, opening, was.ovr);
            }
        }
        for ((scope, age, role), group) in groups {
            group.print(season, scope, age, role);
        }
    }

    fn print_clubs(&self, game: &Game, season: u32, data: &Measurements) {
        let mut ai = Lineups::default();
        let mut world = Lineups::default();
        for team in &game.teams {
            let games = data.kickoffs.get(&team.id).map_or(&[][..], Vec::as_slice);
            let injuries = data.injuries.get(&team.id).copied().unwrap_or_default();
            world.club(games, injuries);
            let scope = if team.id == self.user {
                "user"
            } else {
                ai.club(games, injuries);
                "club"
            };
            let mut club = Lineups::default();
            club.club(games, injuries);
            club.print(season, &format!("scope={scope} id={}", team.id));
        }
        assert!(self.results.games > 0);
        assert_eq!(
            world.games,
            2 * self.results.games,
            "one pair of XIs per captured score"
        );
        assert_eq!(world.games - ai.games, self.user_games.games);
        ai.print(season, "scope=ai");
        world.print(season, "scope=world");
        self.results.print(season, "world");
        self.ai_games.print(season, "ai_vs_ai");
        self.user_games.print(season, "user");
        self.all.print(season, "world");
        self.ai.print(season, "ai");
        self.managed.print(season, "user");
    }
}

impl SeasonObserver for Probe {
    fn on_stats_captured(&mut self, stats: &StatsState) {
        // Each match has two mirror rows, including friendlies. Count the score once.
        let [home, away] = stats.team_matches.as_slice() else {
            panic!("expected two team rows")
        };
        self.results.add(home.goals_for, home.goals_against);
        if home.team_id == self.user || away.team_id == self.user {
            self.user_games.add(home.goals_for, home.goals_against);
        } else {
            self.ai_games.add(home.goals_for, home.goals_against);
        }
    }

    fn on_day_end(&mut self, game: &Game, _: u32, _: u32) {
        for player in &game.players {
            if self
                .same_club
                .get(&player.id)
                .is_some_and(|club| Some(club) != player.team_id.as_ref())
            {
                self.same_club.remove(&player.id);
            }
            if player.retired || player.team_id.is_none() {
                continue;
            }
            self.all.add(player);
            if player.team_id.as_ref() == Some(&self.user) {
                self.managed.add(player);
            } else {
                self.ai.add(player);
            }
        }
        for team in &game.teams {
            if Some(&team.id) == game.manager.team_id.as_ref() {
                assert_eq!(team.id, self.user);
                assert_eq!(team.training_intensity, TrainingIntensity::Medium);
                continue;
            }
            let plan = match (&team.training_focus, &team.training_intensity) {
                (TrainingFocus::Recovery, _) => "recovery",
                (_, TrainingIntensity::High) => "high",
                (_, TrainingIntensity::Medium) => "medium",
                (_, TrainingIntensity::Low) => "low",
            };
            *self.plans.entry(plan).or_default() += 1;
        }
    }

    fn on_before_rollover(&mut self, game: &Game, _: u32) {
        let on = game.clock.current_date.date_naive();
        self.before.clear();
        for player in game.players.iter().filter(|player| !player.retired) {
            let age = age_on_or_unknown(on, &player.date_of_birth);
            let apps = self.appearances.entry(age_band(age)).or_default();
            apps.0 += u64::from(player.stats.appearances);
            apps.1 += 1;
            self.before.insert(
                player.id.clone(),
                Before {
                    ovr: player.ovr,
                    age,
                    club: player.team_id.clone(),
                },
            );
        }
    }

    fn on_season_end(&mut self, game: &Game, _: &EndOfSeasonSummary, season: u32) {
        let on = game.clock.current_date.date_naive();
        let world = distribution_report(game);
        println!(
            "D {season} gate S={:.10} A={:.10} wonderkids={:.10}",
            world.senior_ovr_s_share, world.senior_ovr_a_share, world.wonderkid_share
        );
        println!(
            "D {season} world players={} seniors={} mean={:.3} S={:.3}% A={:.3}% ceilingS={:.3}% ceilingA={:.3}% wonderkids={:.3}%",
            world.players,
            world.seniors,
            world.mean_senior_ovr,
            100.0 * world.senior_ovr_s_share,
            100.0 * world.senior_ovr_a_share,
            100.0 * world.senior_ceiling_s_share,
            100.0 * world.senior_ceiling_a_share,
            100.0 * world.wonderkid_share
        );

        // Retired: here before the rollover, and gone or marked retired after it.
        let now: HashSet<&str> = game
            .players
            .iter()
            .filter(|player| !player.retired)
            .map(|player| player.id.as_str())
            .collect();
        let mut gone: BTreeMap<(&str, &str), (u64, u64)> = BTreeMap::new();
        let mut eligible: BTreeMap<(&str, &str), u64> = BTreeMap::new();
        let mut clubless = 0u64;
        for (id, was) in &self.before {
            let key = (age_band(was.age), tier(was.ovr));
            *eligible.entry(key).or_default() += 1;
            if !now.contains(id.as_str()) {
                let entry = gone.entry(key).or_default();
                entry.0 += 1;
                entry.1 += u64::from(was.ovr);
                clubless += u64::from(was.club.is_none());
            }
        }
        let total: u64 = gone.values().map(|entry| entry.0).sum();
        println!("D {season} retired total={total} of_them_without_a_club={clubless}");
        for ((age, tier), (count, ovr)) in &gone {
            println!(
                "D {season} retired age={age} tier={tier} count={count} of={} mean_ovr={:.2}",
                eligible[&(*age, *tier)],
                *ovr as f64 / *count as f64
            );
        }

        // Every player by age: how good each band is, and how near its ceiling.
        let mut bands: BTreeMap<&str, [u64; 6]> = BTreeMap::new();
        let mut held: BTreeMap<(&str, bool), u64> = BTreeMap::new();
        for player in game.players.iter().filter(|player| !player.retired) {
            let age = age_on_or_unknown(on, &player.date_of_birth);
            let band = bands.entry(age_band(age)).or_default();
            band[0] += 1;
            band[1] += u64::from(player.ovr);
            band[2] += u64::from(player.potential);
            match tier(player.ovr) {
                "S" => band[3] += 1,
                "A" => band[4] += 1,
                _ => {}
            }
            band[5] += u64::from(player.team_id.is_none());
            if age >= SENIOR_MIN_AGE {
                *held
                    .entry((tier(player.ovr), player.team_id.is_some()))
                    .or_default() += 1;
            }
        }
        for (age, [count, ovr, ceiling, s, a, free]) in &bands {
            let n = (*count).max(1) as f64;
            println!(
                "D {season} band age={age} players={count} mean={:.3} ceiling={:.3} S={s} A={a} clubless={free}",
                *ovr as f64 / n,
                *ceiling as f64 / n
            );
        }
        for name in ["S", "A", "B", "rest"] {
            let club = held.get(&(name, true)).copied().unwrap_or(0);
            let free = held.get(&(name, false)).copied().unwrap_or(0);
            println!(
                "D {season} seniors tier={name} with_club={club} clubless={free} clubless_share={:.2}%",
                100.0 * free as f64 / (club + free).max(1) as f64
            );
        }
        let days = self.all.days.max(1) as f64;
        println!(
            "D {season} days injured={:.3}% below40={:.3}%",
            100.0 * self.all.injured as f64 / days,
            100.0 * self.all.tired as f64 / days
        );
        let plans: u64 = self.plans.values().sum();
        for (plan, count) in &self.plans {
            println!(
                "D {season} ai_plan {plan}={:.2}%",
                100.0 * *count as f64 / plans as f64
            );
        }
        for (age, (apps, players)) in &self.appearances {
            println!(
                "D {season} appearances age={age} mean={:.2}",
                *apps as f64 / *players as f64
            );
        }
        let data = training_probe::finish_season().expect("season capture was started");
        self.print_growth(season, &data);
        self.print_clubs(game, season, &data);
        print_rosters(game, season, &self.user);
        *self = Self::opening(game);
    }
}

/// Given a seeded shipped world, when one training arm runs for the requested seasons,
/// then every captured score has two starting sides and each interval reports its own totals.
#[test]
#[ignore = "measurement"]
fn band() {
    let read = |name: &str, default: u64| {
        std::env::var(name).map_or(default, |value| value.parse().unwrap())
    };
    let scope = match std::env::var("SCOPE").as_deref() {
        Ok("everything") => Scope::Everything,
        _ => Scope::Followed,
    };
    let seed = read("SEED", 1);
    let seasons = read("SEASONS", 15) as u32;
    println!(
        "\nD 0 ARM={} seed={seed} seasons={seasons} scope={scope:?} {}",
        training_probe::ARM.name(),
        training_probe::settings()
    );
    let mut game = WorldSpec::shipped(seed).with_scope(scope).build().unwrap();
    println!("D 0 opening {:?}", distribution_report(&game));
    let mut probe = Probe::opening(&game);
    let team = game.teams.iter().find(|t| t.id == probe.user).unwrap();
    println!(
        "D 0 user id={} focus={:?} intensity={:?} schedule={:?}",
        team.id, team.training_focus, team.training_intensity, team.training_schedule
    );
    run_seasons(&mut game, RunOptions::seasons(seasons), &mut probe).unwrap();
    drop(training_probe::finish_season());
}

/// Given eleven starters with one below 70, when reporting readiness, then p10 is rank two.
#[test]
fn the_lower_tail_counts_individual_starts_and_excludes_seventy() {
    let mut sample = Readiness::default();
    sample.add(&[100, 70, 90, 90, 60, 90, 90, 90, 90, 90, 90], false);
    assert_eq!(sample.p10(), 70.0);
    assert_eq!(sample.under70, 1);
    assert_eq!(sample.sum, 950);
}

/// Given a two-game stretch on seven days' rest, when a midweek game interrupts it,
/// then only the third kick-off belongs to the settled sample.
#[test]
fn settled_requires_two_consecutive_weekly_gaps() {
    let mut run = WeekRun::default();
    let first = chrono::NaiveDate::from_ymd_opt(2033, 8, 1).unwrap();
    let settled = [0, 7, 14, 17, 24].map(|d| run.next_match(first + chrono::Duration::days(d)));
    assert_eq!(settled, [false, false, true, false, false]);
}

/// Given eight matches while registered, when four were starts, then half counts as regular.
#[test]
fn half_the_available_starts_qualifies_as_regular() {
    assert!(regular(4, 8));
    assert!(!regular(3, 8));
    assert!(!regular(0, 0));
}
