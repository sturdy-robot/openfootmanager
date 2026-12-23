//! Throwaway measurement for the #806/#807/#809 plan. Never merged.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

use db::probe::{self as save_probe};
use db::save_manager::SaveManager;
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
    dir: std::path::PathBuf,
    manager: SaveManager,
    save_id: Option<String>,
    flushed: HashSet<String>,
    stats: StatsState,
    days: Vec<(Duration, String)>,
    last: Instant,
    season_started: Instant,
}

type Snapshot = BTreeMap<String, HashMap<u64, u64>>;

fn snapshot(path: &std::path::Path) -> Snapshot {
    let mut out = Snapshot::new();
    if !path.exists() {
        return out;
    }
    let db = rusqlite::Connection::open(path).unwrap();
    let tables: Vec<String> = db
        .prepare("SELECT name FROM sqlite_master WHERE type='table'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for table in tables {
        let mut stmt = db.prepare(&format!("SELECT * FROM \"{table}\"")).unwrap();
        let columns = stmt.column_count();
        let mut rows = stmt.query([]).unwrap();
        let held = out.entry(table).or_default();
        while let Some(row) = rows.next().unwrap() {
            let mut hash = DefaultHasher::new();
            for i in 0..columns {
                format!("{:?}", row.get_ref(i).unwrap()).hash(&mut hash);
            }
            *held.entry(hash.finish()).or_insert(0) += 1;
        }
    }
    out
}

impl Probe {
    fn app_saves(&mut self, game: &Game, season: u32) {
        // The app hands the save a clone of the live game and, once it succeeds, drops the
        // journal ids it flushed (src-tauri/src/application/saving.rs). Mirror both.
        let started = Instant::now();
        let mut live = game.clone();
        let stats = self.stats.clone();
        eprintln!(
            "CALLER season={season} clone_game_and_stats_before_save_manager_ms={:.3} (outside every total below)",
            started.elapsed().as_secs_f64() * 1e3
        );
        live.cash_journal_dirty_ids
            .retain(|id| !self.flushed.contains(id));
        for n in 0..6 {
            let kind = if n == 0 {
                "carry".to_string()
            } else {
                format!("unchanged{n}")
            };
            let path = self
                .save_id
                .as_ref()
                .and_then(|id| self.manager.save_db_path(id));
            let before = path.as_deref().map(snapshot).unwrap_or_default();
            let dirty = live.cash_journal_dirty_ids.len();
            assert!(
                std::process::Command::new("sync")
                    .status()
                    .unwrap()
                    .success()
            );
            let _ = save_probe::take();
            let started = Instant::now();
            match self.save_id.clone() {
                None => {
                    self.save_id = Some(
                        self.manager
                            .create_save_with_stats(&live, &stats, "Probe")
                            .unwrap(),
                    )
                }
                Some(id) => self
                    .manager
                    .save_game_with_stats(&live, &stats, &id)
                    .unwrap(),
            }
            let total = started.elapsed().as_secs_f64() * 1e3;
            let parts = save_probe::take();
            self.flushed.extend(live.cash_journal_dirty_ids.drain(..));
            let ms = |n: u128| n as f64 / 1e6;
            let sum: f64 = parts.iter().map(|(_, s)| ms(s.nanos)).sum();
            let listed: Vec<String> = parts
                .iter()
                .map(|(name, s)| format!("{name}={:.3}", ms(s.nanos)))
                .collect();
            let path = self
                .manager
                .save_db_path(self.save_id.as_ref().unwrap())
                .unwrap();
            let bytes = std::fs::metadata(&path).unwrap().len();
            eprintln!(
                "SAVE season={season} kind={kind} total_ms={total:.3} {} unaccounted={:.3} unaccounted_pct={:.2} file_bytes={bytes} dirty_journal_ids={dirty}",
                listed.join(" "),
                total - sum,
                (total - sum) / total * 100.0,
            );
            for (name, s) in &parts {
                if s.json > 0 || s.sql > 0 || s.changes > 0 {
                    eprintln!(
                        "SPLIT season={season} kind={kind} part={name} total_ms={:.3} serde_json_ms={:.3} sql_ms={:.3} else_ms={:.3} rows_changed={}",
                        ms(s.nanos),
                        ms(s.json),
                        ms(s.sql),
                        ms(s.nanos) - ms(s.json) - ms(s.sql),
                        s.changes,
                    );
                }
            }
            let after = snapshot(&path);
            for (table, rows) in &after {
                let count = |m: &HashMap<u64, u64>| m.values().sum::<u64>();
                let was = before.get(table);
                let same: u64 = was.map_or(0, |was| {
                    rows.iter()
                        .map(|(h, c)| *c.min(was.get(h).unwrap_or(&0)))
                        .sum()
                });
                if count(rows) > 0 {
                    eprintln!(
                        "TABLE season={season} kind={kind} table={table} rows_before={} rows_after={} rows_identical_to_before={same}",
                        was.map_or(0, count),
                        count(rows),
                    );
                }
            }
        }
        let path = self
            .manager
            .save_db_path(self.save_id.as_ref().unwrap())
            .unwrap();
        std::fs::copy(path, self.dir.join(format!("season{season}.db"))).unwrap();
    }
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
        eprintln!(
            "ROWCOUNT season={season} player_match_rows={} team_match_rows={}",
            self.stats.player_matches.len(),
            self.stats.team_matches.len(),
        );
        if season == 1 || season == 3 {
            self.app_saves(game, season);
        }
        self.season_started = Instant::now();
        self.last = Instant::now();
    }
}

fn run(label: &'static str, scope: Scope, seasons: u32) {
    let mut game = WorldSpec::shipped(1).with_scope(scope).build().unwrap();
    let dir = std::path::PathBuf::from(std::env::var("PROBE_DIR").unwrap());
    let _ = std::fs::remove_dir_all(&dir);
    let manager = SaveManager::init(&dir.join("saves")).unwrap();
    let mut probe = Probe {
        label,
        dir,
        manager,
        save_id: None,
        flushed: HashSet::new(),
        stats: StatsState::default(),
        days: Vec::new(),
        last: Instant::now(),
        season_started: Instant::now(),
    };
    run_seasons(&mut game, RunOptions::seasons(seasons), &mut probe).unwrap();
}

#[test]
#[ignore = "measurement"]
fn followed() {
    run("followed", Scope::Followed, 3);
}

#[test]
#[ignore = "measurement"]
fn every_match() {
    run("every-match", Scope::Everything, 3);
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
