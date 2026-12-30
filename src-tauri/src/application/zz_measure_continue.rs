//! Throwaway: what Continue sends the desktop and what a save holds in memory. Never merged.
//! SEED=1 SEASONS=3 DUMP=/tmp/x cargo test --release --lib zz_measure_continue -- --ignored --nocapture

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use db::save_manager::SaveManager;
use domain::league::{CompetitionType, FixtureStatus};
use ofm_core::end_of_season;
use ofm_core::game::Game;
use ofm_core::state::{Career, StateManager};
use season_harness::worlds::WorldSpec;

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(bytes: usize) {
    let now = LIVE.fetch_add(bytes, Ordering::Relaxed) + bytes;
    PEAK.fetch_max(now, Ordering::Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        System.dealloc(pointer, layout)
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if size > layout.size() {
            grew(size - layout.size());
        } else {
            LIVE.fetch_sub(layout.size() - size, Ordering::Relaxed);
        }
        System.realloc(pointer, layout, size)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

fn mb(bytes: usize) -> f64 {
    bytes as f64 / 1_000_000.0
}

/// Runs `work`, giving its answer, the milliseconds it took and the most memory it held beyond
/// what was live when it began.
fn measured<R>(work: impl FnOnce() -> R) -> (R, f64, usize) {
    let base = LIVE.load(Ordering::SeqCst);
    PEAK.store(base, Ordering::SeqCst);
    let started = Instant::now();
    let answer = work();
    let took = started.elapsed().as_secs_f64() * 1000.0;
    (answer, took, PEAK.load(Ordering::SeqCst).saturating_sub(base))
}

fn read<R>(state: &StateManager, f: impl FnOnce(&Game) -> R) -> R {
    state.get_game(f).expect("a game")
}

fn change<R>(state: &StateManager, f: impl FnOnce(&mut Game) -> R) -> R {
    state.update_game_for(Career::Active, f).expect("a game")
}

fn play_a_day(state: &StateManager) {
    let mut captures = Vec::new();
    change(state, |game| {
        game.manager.satisfaction = game.manager.satisfaction.max(60);
        game.manager.warning_stage = 0;
        ofm_core::turn::process_day_with_capture(game, &mut |capture| captures.push(capture));
    });
    for capture in captures {
        state.append_stats_state(capture);
    }
}

/// Nothing left to answer in the inbox, so the day is not refused.
fn clear_blockers(state: &StateManager) {
    change(state, |game| {
        for message in &mut game.messages {
            message.read = true;
            for action in &mut message.actions {
                action.resolved = true;
            }
        }
    });
}

fn share_of_the_users_league_played(game: &Game) -> f64 {
    let club = game.manager.team_id.as_deref().expect("employed");
    let league = game
        .competitions
        .iter()
        .find(|c| c.kind == CompetitionType::League && c.participant_ids.iter().any(|id| id == club))
        .expect("the user's league");
    let done = league
        .fixtures
        .iter()
        .filter(|f| f.status == FixtureStatus::Completed)
        .count();
    done as f64 / league.fixtures.len().max(1) as f64
}

fn breakdown(state: &StateManager, at: &str) {
    read(state, |game| {
        let size = |value: serde_json::Value| value.to_string().len();
        let club = game.manager.team_id.clone().unwrap_or_default();
        let (mut reports, mut own, mut count, mut own_count) = (0usize, 0usize, 0u32, 0u32);
        let mut other_results = 0usize;
        for fixture in game.competitions.iter().flat_map(|c| &c.fixtures) {
            let Some(result) = &fixture.result else { continue };
            let Some(report) = &result.report else { continue };
            let bytes = serde_json::to_string(report).unwrap().len();
            other_results += serde_json::to_string(fixture).unwrap().len() - bytes;
            if fixture.home_team_id == club || fixture.away_team_id == club {
                own += bytes;
                own_count += 1;
            } else {
                reports += bytes;
                count += 1;
            }
        }
        let whole = serde_json::to_value(game).unwrap();
        let mut parts: Vec<(String, usize)> = whole
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), value.to_string().len()))
            .collect();
        parts.sort_by(|a, b| b.1.cmp(&a.1));
        let total = size(whole);
        println!(
            "C {at} game_bytes={total} reports_of_others={reports} ({count}) reports_of_own={own} ({own_count}) those_fixtures_without_report={other_results}"
        );
        for (key, bytes) in parts.iter().take(8) {
            println!("C {at} part {key}={bytes}");
        }
        // The mirror repeats the user's league with its reports.
    });
}

fn build_only(state: &StateManager, at: &str) {
    for round in 1..=5 {
        let base = LIVE.load(Ordering::SeqCst);
        let (value, build, build_peak) = measured(|| read(state, REPLY));
        let held = LIVE.load(Ordering::SeqCst).saturating_sub(base);
        let (text, write, write_peak) = measured(|| serde_json::to_string(&value).unwrap());
        let whole_peak = build_peak.max(held + write_peak);
        println!(
            "C {at} build round={round} bytes={} build_ms={build:.0} to_text_ms={write:.0} build_peak_mb={:.0} build_and_text_peak_mb={:.0}",
            text.len(),
            mb(build_peak),
            mb(whole_peak)
        );
        if round == 5 {
            if let Ok(prefix) = std::env::var("DUMP") {
                std::fs::write(format!("{prefix}-{at}.json"), &text).unwrap();
            }
        }
    }
}

/// The end of a reply, read from its text on both branches.
#[derive(serde::Deserialize)]
struct Ending {
    action: String,
    #[serde(default)]
    date: String,
}

/// Presses Continue for a week through the real commands, a match day first refused, then delegated.
fn a_week_of_continue(state: &StateManager, at: &str) {
    for _ in 0..7 {
        clear_blockers(state);
        change(state, |game| {
            game.manager.satisfaction = game.manager.satisfaction.max(60);
            game.manager.warning_stage = 0;
        });
        let (value, took, peak) =
            measured(|| crate::commands::time::advance_one_day_internal(state, Career::Active));
        let value = value.expect("a day");
        let (text, write, write_peak) = measured(|| serde_json::to_string(&value).unwrap());
        let ending: Ending = serde_json::from_str(&text).unwrap();
        let action = ending.action;
        println!(
            "C {at} continue action={action} date={} bytes={} total_ms={took:.0} to_text_ms={write:.0} peak_mb={:.0} to_text_peak_mb={:.0}",
            ending.date,
            text.len(),
            mb(peak),
            mb(write_peak)
        );
        drop((value, text));
        if action != "advanced" {
            let (response, took, peak) = measured(|| {
                super::time_advancement::advance_time_with_mode(state, Career::Active, "delegate")
            });
            let response = response.expect("the day");
            let (text, write, _) = measured(|| serde_json::to_string(&response).unwrap());
            println!(
                "C {at} delegate action={} bytes={} total_ms={took:.0} to_text_ms={write:.0} peak_mb={:.0}",
                response.action,
                text.len(),
                mb(peak)
            );
        }
    }
}

fn save(state: &StateManager, saves: &mut SaveManager, folder: &std::path::Path, at: &str, what: &str) {
    let base = LIVE.load(Ordering::SeqCst);
    let (answer, took, peak) =
        measured(|| super::saving::persist_active_game(state, saves, Career::Active));
    answer.expect("the save");
    let on_disk: u64 = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|entry| entry.ok()?.metadata().ok())
        .map(|meta| meta.len())
        .sum();
    println!(
        "C {at} save what={what} ms={took:.0} live_before_mb={:.0} extra_peak_mb={:.0} folder_mb={:.0}",
        mb(base),
        mb(peak),
        on_disk as f64 / 1_000_000.0
    );
}

fn memory_of(state: &StateManager, at: &str) {
    let (_, _, game) = measured(|| read(state, |game| std::hint::black_box(game.clone())));
    let (_, _, stats) =
        measured(|| state.get_stats_state(|stats| std::hint::black_box(stats.clone())));
    println!("C {at} copies game_mb={:.0} stats_mb={:.0}", mb(game), mb(stats));
    for _ in 0..3 {
        // What a save does under each lock before it writes.
        let (copy, game_ms, _) = measured(|| read(state, |game| game.clone()));
        drop(copy);
        let (lent, stats_ms, _) = measured(|| STATS_FOR_A_SAVE(state));
        drop(lent);
        println!("C {at} held game_lock_ms={game_ms:.1} stats_lock_ms={stats_ms:.3}");
    }
    let mut seasons = std::collections::BTreeMap::<u32, (usize, usize)>::new();
    state.get_stats_state(|stats| {
        for row in &stats.player_matches {
            seasons.entry(row.season).or_default().0 += 1;
        }
        for row in &stats.team_matches {
            seasons.entry(row.season).or_default().1 += 1;
        }
    });
    println!(
        "C {at} rows by_season={seasons:?} player_row_inline_bytes={} team_row_inline_bytes={}",
        std::mem::size_of::<domain::stats::PlayerMatchStatsRecord>(),
        std::mem::size_of::<domain::stats::TeamMatchStatsRecord>()
    );
    // What a profile costs today: it goes through every row held.
    let (club, player) = read(state, |game| {
        let club = game.manager.team_id.clone().unwrap();
        let player = game
            .players
            .iter()
            .filter(|p| p.team_id.as_ref() == Some(&club))
            .max_by_key(|p| p.stats.appearances)
            .unwrap()
            .id
            .clone();
        (club, player)
    });
    let (_, sums, _) =
        measured(|| crate::commands::stats::get_player_stats_overview_internal(state, &player));
    let (_, last, _) = measured(|| {
        crate::commands::stats::get_player_match_history_internal(state, &player, None)
    });
    let (_, team, _) =
        measured(|| crate::commands::stats::get_team_stats_overview_internal(state, &club));
    println!("C {at} profile player={player} club={club} player_sums_ms={sums:.1} player_last_ms={last:.1} team_sums_ms={team:.1}");
}

#[test]
#[ignore = "measurement, run by hand in release mode"]
fn zz_measure_continue() {
    let number = |name: &str, or: u64| {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
    };
    let (seed, seasons) = (number("SEED", 1), number("SEASONS", 3));
    let game = WorldSpec::shipped(seed).build().expect("the world builds");
    let folder = tempfile::tempdir().unwrap();
    let mut saves = SaveManager::init(folder.path()).unwrap();
    let save_id = saves.create_save(&game, "Measured").unwrap();
    let state = StateManager::new();
    state.set_game(game);
    state.set_save_id(save_id);
    // The state the app holds after a new career; captures are appended to it.
    state.set_stats_state(Default::default());
    build_only(&state, "opening");

    for season in 1..=seasons {
        let mut reached = false;
        let mut day = 0;
        while !read(&state, end_of_season::is_season_complete) {
            day += 1;
            assert!(day < 500, "the season never ends");
            if !reached && read(&state, share_of_the_users_league_played) >= 0.95 {
                reached = true;
                let at = format!("s{season}-late");
                println!(
                    "C {at} seed={seed} date={}",
                    read(&state, |game| game.clock.current_date.format("%Y-%m-%d").to_string())
                );
                breakdown(&state, &at);
                build_only(&state, &at);
                memory_of(&state, &at);
                save(&state, &mut saves, folder.path(), &at, "whole-season");
                a_week_of_continue(&state, &at);
                save(&state, &mut saves, folder.path(), &at, "weekly");
                save(&state, &mut saves, folder.path(), &at, "nothing-new");
                save(&state, &mut saves, folder.path(), &at, "nothing-new-again");
                continue;
            }
            play_a_day(&state);
        }
        change(&state, |game| end_of_season::advance_to_next_season(game).map(|_| ()))
            .expect("the rollover");
        println!("C season {season} over after {day} days");
    }
    save(&state, &mut saves, folder.path(), "end", "last");
    if let Ok(prefix) = std::env::var("DUMP") {
        let kept = format!("{prefix}-saves");
        std::fs::create_dir_all(&kept).unwrap();
        for entry in std::fs::read_dir(folder.path()).unwrap().flatten() {
            if entry.file_type().unwrap().is_file() {
                std::fs::copy(entry.path(), std::path::Path::new(&kept).join(entry.file_name())).unwrap();
            }
        }
    }
    let id = state.get_save_id().unwrap();
    let (loaded, took, _) = measured(|| saves.load_stats_state(&id).unwrap());
    println!("C end load_history ms={took:.0} rows={}", loaded.player_matches.len());
}

// The one part that differs between the two branches: how the reply is built, and what a save takes
// from the match history.
const REPLY: fn(&Game) -> crate::commands::time::AdvanceResponse =
    |game| crate::commands::time::AdvanceResponse {
        outcome: crate::commands::time::AdvanceOutcome {
            action: "advanced",
            date: Some("x".to_string()),
            ..Default::default()
        },
        game: game.clone(),
    };
const STATS_FOR_A_SAVE: fn(&StateManager) -> std::sync::Arc<domain::stats::StatsState> =
    |state| state.share_stats_state().unwrap();
