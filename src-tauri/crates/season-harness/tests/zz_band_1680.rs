//! Throwaway: why the settled world has fewer A players once every match is played. Never merged.
//! SCOPE=followed|everything SEED=1 SEASONS=15 cargo test --release -p season-harness --test zz_band_1680 -- --ignored --nocapture

use std::collections::{BTreeMap, HashMap, HashSet};

use domain::age::age_on_or_unknown;
use domain::team::{TrainingFocus, TrainingIntensity};
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::Game;
use ofm_core::player_tier::{PlayerTier, player_tier};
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
    club: bool,
}

#[derive(Default)]
struct Probe {
    before: HashMap<String, Before>,
    /// Counted over club players and every day of the season.
    player_days: u64,
    injured_days: u64,
    tired_days: u64,
    /// The plan of every AI club on every day: High, Medium, Low or a recovery focus.
    plans: BTreeMap<&'static str, u64>,
    /// Matches in the player's own season figures at the rollover, by age band.
    appearances: BTreeMap<&'static str, (u64, u64)>,
}

impl SeasonObserver for Probe {
    fn on_day_end(&mut self, game: &Game, _: u32, _: u32) {
        for player in &game.players {
            if player.retired || player.team_id.is_none() {
                continue;
            }
            self.player_days += 1;
            self.injured_days += u64::from(player.injury.is_some());
            self.tired_days += u64::from(player.injury.is_none() && player.condition < 40);
        }
        for team in &game.teams {
            if Some(&team.id) == game.manager.team_id.as_ref() {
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
                    club: player.team_id.is_some(),
                },
            );
        }
    }

    fn on_season_end(&mut self, game: &Game, _: &EndOfSeasonSummary, season: u32) {
        let on = game.clock.current_date.date_naive();
        let world = distribution_report(game);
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
                clubless += u64::from(!was.club);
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
        let days = self.player_days.max(1) as f64;
        println!(
            "D {season} days injured={:.3}% below40={:.3}%",
            100.0 * self.injured_days as f64 / days,
            100.0 * self.tired_days as f64 / days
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
        *self = Self::default();
    }
}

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
    let mut game = WorldSpec::shipped(read("SEED", 1))
        .with_scope(scope)
        .build()
        .unwrap();
    println!("D 0 opening {:?}", distribution_report(&game));
    run_seasons(
        &mut game,
        RunOptions::seasons(read("SEASONS", 15) as u32),
        &mut Probe::default(),
    )
    .unwrap();
}
