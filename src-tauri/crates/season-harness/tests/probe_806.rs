//! Throwaway measurement for the #806/#807/#809 plan. Never merged.

use std::time::{Duration, Instant};

use db::game_database::GameDatabase;
use db::game_persistence::GamePersistenceWriter;
use domain::stats::StatsState;
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::Game;
use ofm_core::turn::probe;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::{Scope, WorldSpec};

fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1e6
}

fn memory(field: &str) -> String {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find(|line| line.starts_with(field))
        .unwrap_or("?")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn size_of<T: serde::Serialize>(value: &T) -> f64 {
    mb(serde_json::to_vec(value).unwrap().len())
}

struct Probe {
    label: &'static str,
    save: std::path::PathBuf,
    stats: StatsState,
    days: Vec<(Duration, String)>,
    last: Instant,
    season_started: Instant,
}

impl SeasonObserver for Probe {
    fn on_stats_captured(&mut self, stats: &StatsState) {
        self.stats
            .player_matches
            .extend(stats.player_matches.iter().cloned());
        self.stats
            .team_matches
            .extend(stats.team_matches.iter().cloned());
    }

    fn on_day_end(&mut self, game: &Game, _: u32, _: u32) {
        self.days.push((
            self.last.elapsed(),
            game.clock.current_date.date_naive().to_string(),
        ));
        self.last = Instant::now();
    }

    fn on_season_end(&mut self, game: &Game, _: &EndOfSeasonSummary, season: u32) {
        let took = self.season_started.elapsed();
        let rollover = self.last.elapsed();
        self.days.sort();
        let at = |f: f64| self.days[((self.days.len() - 1) as f64 * f) as usize].clone();
        eprintln!(
            "PROBE {} season {season}: total {took:.1?}, of it kick-off+engine {:.1}s, applying results {:.1}s, rollover {rollover:.1?}; {} days: p50 {:?} p90 {:?} p99 {:?} slowest {:?}",
            self.label,
            probe::take(&probe::PLAY_NANOS),
            probe::take(&probe::APPLY_NANOS),
            self.days.len(),
            at(0.5),
            at(0.9),
            at(0.99),
            at(1.0),
        );
        self.days.clear();
        eprintln!(
            "PROBE {} season {season}: counts players {}, without a club {}, career entries {}, transfer entries in competitions {}, staff {}, managers {}, retired players {}, messages {}, news {}, forecasts {}",
            self.label,
            game.players.len(),
            game.players.iter().filter(|p| p.team_id.is_none()).count(),
            game.players.iter().map(|p| p.career.len()).sum::<usize>(),
            game.competitions
                .iter()
                .map(|c| c.transfer_log.len())
                .sum::<usize>(),
            game.staff.len(),
            game.managers.len(),
            game.retired_players.len(),
            game.messages.len(),
            game.news.len(),
            game.board.forecasts.len(),
        );

        let started = Instant::now();
        let copy = game.clone();
        let clone_time = started.elapsed();
        drop(copy);
        let started = Instant::now();
        let json = serde_json::to_vec(game).unwrap().len();
        let json_time = started.elapsed();
        eprintln!(
            "PROBE {} season {season}: game JSON {:.1} MB in {json_time:.1?}, clone {clone_time:.1?}; parts: competitions {:.1}, edition_archive {:.1}, players {:.1}, teams {:.1}, managers {:.1}, news {:.1}, messages {:.1}, board {:.1} MB; memory {} {}",
            self.label,
            mb(json),
            size_of(&game.competitions),
            size_of(&game.edition_archive),
            size_of(&game.players),
            size_of(&game.teams),
            size_of(&game.managers),
            size_of(&game.news),
            size_of(&game.messages),
            size_of(&game.board),
            memory("VmRSS"),
            memory("VmHWM"),
        );
        let db = GameDatabase::open(&self.save).unwrap();
        let mut saves = Vec::new();
        for _ in 0..3 {
            let started = Instant::now();
            GamePersistenceWriter::write_game_and_stats(&db, game, &self.stats, "probe", "Probe")
                .unwrap();
            saves.push(started.elapsed());
        }
        eprintln!(
            "PROBE {} season {season}: save writes {saves:.1?} (first carries the season, the rest change nothing); file {:.1} MB; player-match rows {}, team-match rows {}",
            self.label,
            mb(std::fs::metadata(&self.save).unwrap().len() as usize),
            self.stats.player_matches.len(),
            self.stats.team_matches.len(),
        );
        self.season_started = Instant::now();
        self.last = Instant::now();
    }
}

fn run(label: &'static str, scope: Scope, seasons: u32) {
    let mut game = WorldSpec::shipped(1).with_scope(scope).build().unwrap();
    let save = std::env::temp_dir().join(format!("probe-806-{label}-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&save);
    let mut probe = Probe {
        label,
        save: save.clone(),
        stats: StatsState::default(),
        days: Vec::new(),
        last: Instant::now(),
        season_started: Instant::now(),
    };
    run_seasons(&mut game, RunOptions::seasons(seasons), &mut probe).unwrap();
    let _ = std::fs::remove_file(&save);
}

#[test]
#[ignore = "measurement"]
fn followed() {
    run("followed", Scope::Followed, 3);
}

#[test]
#[ignore = "measurement"]
fn every_match() {
    run("every-match", Scope::Everything, 12);
}

/// What creating a career costs today, with and without the twelve generated seasons.
#[test]
#[ignore = "measurement"]
fn career_creation_today() {
    let started = Instant::now();
    let mut game = WorldSpec::shipped(1).build().unwrap();
    eprintln!(
        "PROBE world and career without history: {:.1?}",
        started.elapsed()
    );
    let began = game.clock.start_date.format("%Y-%m-%d").to_string();
    for competition in &game.competitions {
        let missed = competition
            .fixtures
            .iter()
            .filter(|f| f.status == domain::league::FixtureStatus::Completed && f.date < began)
            .count();
        if missed > 0 {
            eprintln!(
                "PROBE catch-up {}: {missed} matches before the career",
                competition.id
            );
        }
    }
    let started = Instant::now();
    ofm_core::history_generation::generate_past_world_history(&mut game, 2033, 12);
    eprintln!("PROBE twelve generated seasons: {:.1?}", started.elapsed());
}
