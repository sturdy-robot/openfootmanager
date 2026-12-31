//! Whether playing a day's matches on several threads is worth it (#849).
//!
//! Measurement only, run by hand in release mode:
//!
//! `cargo test --release -p season-harness --test measure_parallel_day -- --ignored --nocapture`
//!
//! `OFM_PROBE_SEASON=8` plays seven seasons first and measures the eighth; without it, the first.
//! `OFM_PROBE_SCOPE=followed` or `everything` measures one of the two worlds; without it, both.

use std::hint::black_box;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use domain::league::{CompetitionType, FixtureStatus};
use ofm_core::end_of_season::is_season_complete;
use ofm_core::game::Game;
use ofm_core::live_match_manager::{MatchMode, create_live_match, play_unwatched_fixture};
use ofm_core::matchday::fixture_allows_extra_time;
use ofm_core::turn::{apply_match_report, process_day_with_capture};
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::{Scope, WorldSpec};

const SAMPLED_MATCHES: usize = 48;
const ROUNDS: usize = 20;
/// How often the split plays each sampled match, to even out the noise of a single one.
const PASSES: u32 = 10;
const THREADS: [usize; 4] = [1, 2, 4, 8];
const MOST_DAYS: usize = 400;

/// The club matches due today, as (competition, fixture).
fn due_today(game: &Game) -> Vec<(usize, usize)> {
    let today = game.clock.current_date.format("%Y-%m-%d").to_string();
    let mut due = Vec::new();
    for (index, competition) in game.competitions.iter().enumerate() {
        if competition.kind == CompetitionType::InternationalNation {
            continue;
        }
        for (fixture_index, fixture) in competition.fixtures.iter().enumerate() {
            if fixture.date == today && fixture.status == FixtureStatus::Scheduled {
                due.push((index, fixture_index));
            }
        }
    }
    due
}

struct Day {
    date: String,
    took: Duration,
    matches: usize,
    match_work: Duration,
}

/// Plays one real day. Every match hands over its statistics half way through being applied, so the
/// time between the first and the last hand-over is the work of all matches but one.
fn play_the_day(game: &mut Game) -> Day {
    let date = game.clock.current_date.format("%Y-%m-%d").to_string();
    // As the harness driver does: a manager nobody plays would be sacked.
    game.manager.satisfaction = game.manager.satisfaction.max(60);
    game.manager.warning_stage = 0;
    let mut seen: Vec<Instant> = Vec::new();
    let started = Instant::now();
    process_day_with_capture(game, &mut |_stats| seen.push(Instant::now()));
    let took = started.elapsed();
    let matches = seen.len();
    let match_work = match (seen.first(), seen.last()) {
        (Some(first), Some(last)) if matches > 1 => {
            (*last - *first).mul_f64(matches as f64 / (matches - 1) as f64)
        }
        _ => Duration::ZERO,
    };
    Day {
        date,
        took,
        matches,
        match_work,
    }
}

/// A match with a game of its own: only its two clubs' players and its own competition, in the slot
/// set-up reads. The public functions then search about as little as a real day does.
struct OneMatch {
    game: Game,
    fixture: usize,
}

/// The sampled matches of `morning`, each kicked off once, so a side short of players has had its
/// kick-off signings and playing the match again changes nothing. A side nobody can field is left out.
fn sample_of(mut morning: Game) -> Vec<OneMatch> {
    let picked = spread(&due_today(&morning), SAMPLED_MATCHES);
    let competitions = std::mem::take(&mut morning.competitions);
    let players = std::mem::take(&mut morning.players);
    morning.league = None;
    morning.archived_messages.clear();
    morning.retired_players.clear();
    morning.retired_managers.clear();
    picked
        .into_iter()
        .filter_map(|(competition, fixture)| {
            let league = competitions[competition].clone();
            let tie = &league.fixtures[fixture];
            let clubs = [tie.home_team_id.clone(), tie.away_team_id.clone()];
            let mut game = morning.clone();
            game.players = players
                .iter()
                .filter(|player| {
                    player
                        .team_id
                        .as_ref()
                        .is_some_and(|club| clubs.contains(club))
                })
                .cloned()
                .collect();
            game.league = Some(league);
            let mut one = OneMatch { game, fixture };
            set_up_and_play(&mut one).then_some(one)
        })
        .collect()
}

/// Kicks off and plays the match as the day's sweep does, and applies nothing. False for a side
/// nobody can field.
fn set_up_and_play(one: &mut OneMatch) -> bool {
    black_box(play_unwatched_fixture(&mut one.game, one.fixture)).is_ok()
}

#[derive(Default)]
struct Split {
    matches: u32,
    set_up: Duration,
    engine: Duration,
    apply: Duration,
}

/// The engine is timed alone on a session of the same match, which has the same draws. Set-up is what
/// is left of the whole: the public functions do not let it be timed on the path of an unwatched match.
fn split_of(sample: &mut [OneMatch]) -> Split {
    let mut split = Split::default();
    let mut set_up_and_engine = Duration::ZERO;
    for one in &mut *sample {
        for _ in 0..PASSES {
            let started = Instant::now();
            black_box(set_up_and_play(one));
            set_up_and_engine += started.elapsed();

            let extra_time = fixture_allows_extra_time(&one.game, one.fixture);
            let mut session =
                create_live_match(&one.game, one.fixture, MatchMode::Instant, extra_time)
                    .expect("the match kicked off before");
            let started = Instant::now();
            session.run_to_completion();
            black_box(session.match_state.into_report());
            split.engine += started.elapsed();
        }
    }
    split.set_up = set_up_and_engine.saturating_sub(split.engine) / PASSES;
    split.engine /= PASSES;

    for one in sample {
        let played = play_unwatched_fixture(&mut one.game, one.fixture)
            .expect("the match kicked off before");
        let started = Instant::now();
        apply_match_report(
            &mut one.game,
            one.fixture,
            &played.home_team_id,
            &played.away_team_id,
            &played.report,
        );
        split.apply += started.elapsed();
        split.matches += 1;
    }
    split
}

/// The wall time of `ROUNDS` times the sample on `threads` threads, taking the next match as each
/// is free, as the design does. A lock is never waited for in practice: the same match comes round
/// again only after the whole sample.
fn time_on(sample: &[Mutex<OneMatch>], threads: usize) -> Duration {
    let next = AtomicUsize::new(0);
    let total = sample.len() * ROUNDS;
    let play_what_is_left = || {
        loop {
            let turn = next.fetch_add(1, Ordering::Relaxed);
            if turn >= total {
                break;
            }
            let mut one = sample[turn % sample.len()]
                .lock()
                .expect("no thread panicked");
            black_box(set_up_and_play(&mut one));
        }
    };
    let started = Instant::now();
    std::thread::scope(|scope| {
        for _ in 1..threads {
            scope.spawn(&play_what_is_left);
        }
        play_what_is_left();
    });
    started.elapsed()
}

/// `count` matches spread evenly over the day, so every competition has a share.
fn spread(due: &[(usize, usize)], count: usize) -> Vec<(usize, usize)> {
    let count = count.min(due.len());
    (0..count).map(|n| due[n * due.len() / count]).collect()
}

fn percent(part: Duration, whole: Duration) -> f64 {
    100.0 * part.as_secs_f64() / whole.as_secs_f64().max(f64::EPSILON)
}

struct NotWatched;

impl SeasonObserver for NotWatched {}

fn measure(label: &str, scope: Scope, season_number: u32) {
    let mut game = WorldSpec::shipped(1)
        .with_scope(scope)
        .build()
        .expect("the world builds");
    run_seasons(
        &mut game,
        RunOptions::seasons(season_number - 1),
        &mut NotWatched,
    )
    .expect("the seasons before are played");

    // The morning of the day with the most matches is kept, and measured in parts afterwards.
    let mut busiest_morning: Option<(usize, Game)> = None;
    let mut days: Vec<Day> = Vec::new();
    while !is_season_complete(&game) && days.len() < MOST_DAYS {
        let due = due_today(&game).len();
        if due > busiest_morning.as_ref().map_or(0, |(most, _)| *most) {
            busiest_morning = Some((due, game.clone()));
        }
        days.push(play_the_day(&mut game));
        assert!(game.manager.team_id.is_some(), "the manager kept the club");
    }

    let season: Duration = days.iter().map(|day| day.took).sum();
    let match_work: Duration = days.iter().map(|day| day.match_work).sum();
    let matches: usize = days.iter().map(|day| day.matches).sum();
    eprintln!(
        "P849 {label} SEASON: {} days in {season:.1?}; {matches} matches took {match_work:.1?} ({:.1}%), {:.2?} each",
        days.len(),
        percent(match_work, season),
        match_work / u32::try_from(matches.max(1)).unwrap()
    );
    let busiest = days
        .iter()
        .max_by_key(|day| day.matches)
        .expect("a season has days");
    let slowest = days
        .iter()
        .max_by_key(|day| day.took)
        .expect("a season has days");
    for (name, day) in [("BUSIEST", busiest), ("SLOWEST", slowest)] {
        eprintln!(
            "P849 {label} {name} DAY {}: {:.1?}; {} matches took {:.1?} ({:.1}%)",
            day.date,
            day.took,
            day.matches,
            day.match_work,
            percent(day.match_work, day.took)
        );
    }

    let (_, morning) = busiest_morning.expect("a season has a match day");
    let sample: Vec<Mutex<OneMatch>> = sample_of(morning).into_iter().map(Mutex::new).collect();
    assert!(!sample.is_empty(), "the busiest day has a match to play");

    // Thread times first: they leave the sample as it was, and applying does not.
    time_on(&sample, 1); // warms the caches; not counted
    let alone = time_on(&sample, 1);
    let mut best_speed_up: f64 = 1.0;
    for threads in THREADS {
        let took = time_on(&sample, threads);
        let speed_up = alone.as_secs_f64() / took.as_secs_f64();
        if threads <= 4 {
            best_speed_up = best_speed_up.max(speed_up);
        }
        eprintln!("P849 {label} SCALING {threads} thread(s): {took:.1?}, {speed_up:.2} times");
    }

    let mut sample: Vec<OneMatch> = sample
        .into_iter()
        .map(|one| one.into_inner().expect("no thread panicked"))
        .collect();
    let split = split_of(&mut sample);
    let whole = split.set_up + split.engine + split.apply;
    let each = |part: Duration| part / split.matches.max(1);
    eprintln!(
        "P849 {label} SPLIT over {} matches: set-up {:.2?} ({:.0}%), engine {:.2?} ({:.0}%), apply {:.2?} ({:.0}%); together {:.2?}, to compare with the season's figure for each",
        split.matches,
        each(split.set_up),
        percent(split.set_up, whole),
        each(split.engine),
        percent(split.engine, whole),
        each(split.apply),
        percent(split.apply, whole),
        each(whole)
    );

    let ahead = 1.0 - percent(split.apply, whole) / 100.0;
    let saved = |work: Duration| work.mul_f64(ahead * (1.0 - 1.0 / best_speed_up));
    eprintln!(
        "P849 {label} WOULD SAVE with up to 4 threads: {:.0?} on the busiest day, {:.1?} a season",
        saved(busiest.match_work),
        saved(match_work)
    );
}

/// Given the shipped world,
/// When a season is played, and its busiest day's matches are timed in parts and on several threads,
/// Then the share of matches in a day, the split of a match, and what threads would save are printed.
#[test]
#[ignore = "measurement, run by hand in release mode"]
fn what_playing_a_day_on_several_threads_would_save() {
    let season_number: u32 = std::env::var("OFM_PROBE_SEASON").map_or(1, |season| {
        season.parse().expect("OFM_PROBE_SEASON is a season number")
    });
    assert!(season_number > 0, "the first season is 1");
    let only = std::env::var("OFM_PROBE_SCOPE").ok();
    let worlds = [
        ("followed", Scope::Followed),
        ("everything", Scope::Everything),
    ];
    assert!(
        only.as_deref()
            .is_none_or(|only| worlds.iter().any(|(name, _)| *name == only)),
        "OFM_PROBE_SCOPE is followed or everything"
    );
    for (name, scope) in worlds {
        if only.as_deref().is_none_or(|only| only == name) {
            measure(
                &format!("season {season_number} {name}"),
                scope,
                season_number,
            );
        }
    }
}
