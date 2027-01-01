//! Scratch branch only: the stop limits for the youth and free agent rules, one line a season.
//!
//! `OFM_MEASURE_SEED=1 cargo test --release -p season-harness --test measure_youth_rules -- --ignored --nocapture`
//!
//! With `OFM_MARK_EVERYONE=1` every player there on day one is protected from the two leaving rules.

use std::collections::{BTreeMap, HashSet};

use domain::age::age_on_or_unknown;
use domain::date::Day;
use domain::player::{Player, SquadRole};
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::Game;
use ofm_core::squad_floor::squad_shortfall;
use season_harness::distribution::distribution_report;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::WorldSpec;

fn is_a_tier(player: &Player) -> bool {
    player.ovr.max(player.potential) >= 77
}

fn by_nation(game: &Game) -> BTreeMap<String, usize> {
    let mut nations = BTreeMap::new();
    for player in game.players.iter().filter(|player| !player.retired) {
        *nations.entry(player.football_nation.clone()).or_default() += 1;
    }
    nations
}

#[derive(Default)]
struct Log {
    free_a_tier: HashSet<String>,
    nations: BTreeMap<String, usize>,
    top_ups: usize,
    retired: usize,
    known: HashSet<String>,
}

impl SeasonObserver for Log {
    fn on_before_rollover(&mut self, game: &Game, _season: u32) {
        self.nations = by_nation(game);
        self.retired = game.retired_players.len();
    }

    fn on_season_end(&mut self, game: &Game, _summary: &EndOfSeasonSummary, season: u32) {
        let users = game.manager.team_id.as_deref();
        let ai: Vec<_> = game
            .teams
            .iter()
            .filter(|team| Some(team.id.as_str()) != users)
            .collect();
        let below_zero = game.teams.iter().filter(|team| team.finance < 0).count();
        let short = ai
            .iter()
            .filter(|team| !squad_shortfall(game, &team.id).is_empty())
            .count();
        let free: Vec<&Player> = game
            .players
            .iter()
            .filter(|player| player.team_id.is_none() && !player.retired)
            .collect();
        let free_a_tier: HashSet<String> = free
            .iter()
            .filter(|player| is_a_tier(player))
            .map(|player| player.id.clone())
            .collect();
        let seniors: Vec<&Player> = game
            .players
            .iter()
            .filter(|player| player.team_id.is_some() && player.squad_role == SquadRole::Senior)
            .filter(|player| (70..=76).contains(&player.ovr))
            .collect();
        let on_500 = seniors.iter().filter(|player| player.wage() == 500).count();
        let now = by_nation(game);
        let taken_under_18: Vec<_> = self
            .nations
            .iter()
            .filter(|(nation, before)| {
                **before >= 18 && now.get(*nation).copied().unwrap_or(0) < 18
            })
            .map(|(nation, _)| nation.as_str())
            .collect();
        let ages: Vec<i32> = game
            .retired_players
            .iter()
            .skip(self.retired)
            .filter_map(|player| {
                let day = Day::parse_lenient(&player.retired_on)?;
                Some(age_on_or_unknown(day.into(), &player.date_of_birth))
            })
            .collect();
        let today = game.clock.today();
        let mut kept_past_21: BTreeMap<&str, usize> = BTreeMap::new();
        let mut academy = 0;
        let mut kept_by_nation: BTreeMap<&str, usize> = BTreeMap::new();
        for player in game.players.iter().filter(|player| {
            player.team_id.is_some() && !player.retired && player.squad_role == SquadRole::Youth
        }) {
            academy += 1;
            if age_on_or_unknown(today.into(), &player.date_of_birth) >= 21 {
                *kept_past_21
                    .entry(player.team_id.as_deref().unwrap())
                    .or_default() += 1;
                *kept_by_nation
                    .entry(player.football_nation.as_str())
                    .or_default() += 1;
            }
        }
        let new_recruits = game
            .players
            .iter()
            .filter(|player| {
                player.squad_role == SquadRole::Youth && !self.known.contains(&player.id)
            })
            .count();
        self.known = game
            .players
            .iter()
            .map(|player| player.id.clone())
            .collect();
        eprintln!(
            "season {season}: academy players {academy}, of 21 or more {} at {} clubs (most at one {}), \
             from {} nations | recruits {new_recruits} | nations under 18: {}",
            kept_past_21.values().sum::<usize>(),
            kept_past_21.len(),
            kept_past_21.values().max().copied().unwrap_or(0),
            kept_by_nation.len(),
            by_nation(game)
                .values()
                .filter(|count| **count < 18)
                .count(),
        );
        let world = distribution_report(game);
        eprintln!(
            "season {season}: players {} without a club {} | S {:.2}% A {:.2}% wonderkids {:.3}% | \
             below zero {:.1}% | A tier free twice running {} (now {}) | short clubs {short}, \
             top-ups so far {} | nations taken under 18 {taken_under_18:?} | 70-76 on 500 {:.1}% | \
             left at the rollover {} of whom under 23 {}, 23 to 32 {} | scouts and managers from \
             players {} | archive {}",
            game.players.len(),
            free.len(),
            world.club_senior_ovr_s_share * 100.0,
            world.club_senior_ovr_a_share * 100.0,
            world.wonderkid_share * 100.0,
            below_zero as f64 * 100.0 / game.teams.len() as f64,
            free_a_tier.intersection(&self.free_a_tier).count(),
            free_a_tier.len(),
            {
                self.top_ups = self.top_ups.max(game.squad_floor_top_ups.len());
                self.top_ups
            },
            on_500 as f64 * 100.0 / seniors.len().max(1) as f64,
            ages.len(),
            ages.iter().filter(|age| **age < 23).count(),
            ages.iter().filter(|age| (23..33).contains(*age)).count(),
            game.staff
                .iter()
                .filter(|staff| staff.id.starts_with("staff_retired_scout_"))
                .count()
                + game
                    .managers
                    .iter()
                    .filter(|manager| manager.id.starts_with("mgr_retired_"))
                    .count(),
            game.retired_players.len(),
        );
        self.free_a_tier = free_a_tier;
    }
}

#[test]
#[ignore = "measurement: prints, asserts nothing"]
fn measure_the_youth_rules_over_twenty_seasons() {
    let seed = std::env::var("OFM_MEASURE_SEED")
        .ok()
        .and_then(|seed| seed.parse().ok())
        .unwrap_or(1);
    let mut game = WorldSpec::shipped(seed).build().expect("the world builds");
    if std::env::var("OFM_MARK_EVERYONE").is_ok() {
        for player in &mut game.players {
            player.protected_from_leaving = true;
        }
    }
    let started = std::time::Instant::now();
    run_seasons(&mut game, RunOptions::seasons(20), &mut Log::default()).expect("the seasons play");
    eprintln!("seed {seed}: twenty seasons in {:?}", started.elapsed());
}
