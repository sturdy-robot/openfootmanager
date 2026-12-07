//! How the board judges its manager, by where the club's squad ranks in its league (#1509).
//!
//! Two measurements, both with nothing holding the manager in the job:
//!
//! * **The player's manager.** For each league of England and Portugal, a career starts at one
//!   club per squad-strength decile and plays up to [`SEASONS`] seasons, until the board sacks
//!   them. Each run reports the board's position target, where the club finished, its points
//!   against the points its reputation predicted, the satisfaction path split into what league
//!   matches, other days (the weekly finance pressure) and the season-end objectives moved, the
//!   warnings, and the sacking. Seasons are also grouped by the result against the target, which
//!   is what the board's pass bands are stated in. The harness's manager makes no decisions, so
//!   a club's points against the fit show how far that handicaps it.
//!   Argentina is left out: its split season does not end with the others.
//! * **Every AI manager.** One run per seed with every English and Portuguese club simulated in
//!   full and the player's manager held in the job: each mid-season departure by the club's
//!   decile, the AI managers' satisfaction at each season's end, and one line per club-season, so
//!   a candidate rule can be replayed offline without another run.
//!
//! `BOARD_SEEDS` sets the number of seeds (default 10), `BOARD_SEED_FIRST` the first (default 1).
//!
//! The squad ranking is the game's one strength rule (`ofm_core::catchup::club_strengths`), read
//! at kick-off. The points a club's reputation predicted are a least-squares line through its
//! division's final points per game against reputation: the shape of the fit in
//! `ofm_core::reputation`, redone here as a statistic of the measurement, not as a game rule.
//!
//! Measurement only: the test is `#[ignore]`d and prints its numbers, so it runs outside the PR
//! gate, in release mode:
//!
//! `cargo test --release -p season-harness --test measure_board -- --ignored --nocapture`

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use domain::league::{CompetitionType, League, StandingEntry};
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::{Game, ObjectiveType};
use season_harness::driver::{HarnessError, RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::{Scope, WorldSpec};

const SEASONS: u32 = 5;
const DECILES: usize = 10;
/// The nations whose leagues the player's manager is placed in: they share one calendar.
const USER_NATIONS: [&str; 2] = ["ENG", "PT"];

// ---------------------------------------------------------------------------------------------
// Leagues and ranks
// ---------------------------------------------------------------------------------------------

/// One league's clubs, strongest squad first.
#[derive(Clone)]
struct RankedLeague {
    id: String,
    name: String,
    nation: String,
    clubs: Vec<String>,
}

impl RankedLeague {
    fn decile_of(&self, rank: usize) -> usize {
        rank * DECILES / self.clubs.len().max(1)
    }

    /// The club in the middle of decile `decile` (0 = strongest).
    fn club_in_decile(&self, decile: usize) -> Option<(usize, &str)> {
        let rank = ((2 * decile + 1) * self.clubs.len()) / (2 * DECILES);
        self.clubs.get(rank).map(|club| (rank, club.as_str()))
    }
}

fn league_clubs(league: &League) -> Vec<String> {
    let mut clubs: Vec<String> = if league.standings.is_empty() {
        league.participant_ids.clone()
    } else {
        league
            .standings
            .iter()
            .map(|entry| entry.team_id.clone())
            .collect()
    };
    clubs.sort();
    clubs.dedup();
    clubs
}

fn club_nation<'a>(game: &'a Game, club: &str) -> &'a str {
    game.teams
        .iter()
        .find(|team| team.id == club)
        .map_or("", |team| team.football_nation.as_str())
}

/// Every league of the world, its clubs ranked by squad strength. A league whose clubs repeat an
/// earlier one (a split season's second half) is listed once.
fn ranked_leagues(game: &Game) -> Vec<RankedLeague> {
    let mut seen: HashSet<Vec<String>> = HashSet::new();
    let mut leagues = Vec::new();
    for league in game
        .competitions
        .iter()
        .filter(|league| league.kind == CompetitionType::League)
    {
        let clubs = league_clubs(league);
        if clubs.len() < DECILES || !seen.insert(clubs.clone()) {
            continue;
        }
        let strengths = ofm_core::catchup::club_strengths(game, clubs.iter().map(String::as_str));
        let mut ranked = clubs.clone();
        ranked.sort_by(|a, b| {
            let (sa, sb) = (strengths[a], strengths[b]);
            sb.total_cmp(&sa).then_with(|| a.cmp(b))
        });
        leagues.push(RankedLeague {
            id: league.id.clone(),
            name: league.name.clone(),
            nation: club_nation(game, &ranked[0]).to_string(),
            clubs: ranked,
        });
    }
    leagues
}

/// The table in finishing order: points, then goal difference, then goals scored.
fn table(league: &League) -> Vec<&StandingEntry> {
    let mut entries: Vec<&StandingEntry> = league.standings.iter().collect();
    entries.sort_by(|a, b| {
        let gd =
            |entry: &StandingEntry| i64::from(entry.goals_for) - i64::from(entry.goals_against);
        b.points
            .cmp(&a.points)
            .then_with(|| gd(b).cmp(&gd(a)))
            .then_with(|| b.goals_for.cmp(&a.goals_for))
    });
    entries
}

fn league_of<'a>(game: &'a Game, club: &str) -> Option<&'a League> {
    game.competitions.iter().find(|league| {
        league.kind == CompetitionType::League
            && league.standings.iter().any(|entry| entry.team_id == club)
    })
}

fn points_per_game(entry: &StandingEntry) -> f64 {
    if entry.played == 0 {
        0.0
    } else {
        f64::from(entry.points) / f64::from(entry.played)
    }
}

/// Least squares of `y` on `x`: (intercept, slope, residual spread, R²).
fn fit(pairs: &[(f64, f64)]) -> (f64, f64, f64, f64) {
    let n = pairs.len().max(1) as f64;
    let mx = pairs.iter().map(|p| p.0).sum::<f64>() / n;
    let my = pairs.iter().map(|p| p.1).sum::<f64>() / n;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (x, y) in pairs {
        sxy += (x - mx) * (y - my);
        sxx += (x - mx).powi(2);
        syy += (y - my).powi(2);
    }
    let slope = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    let intercept = my - slope * mx;
    let residual: f64 = pairs
        .iter()
        .map(|(x, y)| (y - intercept - slope * x).powi(2))
        .sum();
    let r2 = if syy > 0.0 { 1.0 - residual / syy } else { 0.0 };
    (intercept, slope, (residual / n).sqrt(), r2)
}

/// Each club's points minus the points its reputation predicted over the season, from the
/// division's own fit (slope never negative, as the game's fit).
fn points_above_reputation_fit(game: &Game, league: &League) -> HashMap<String, f64> {
    let pairs: Vec<(String, f64, f64, u32)> = league
        .standings
        .iter()
        .filter_map(|entry| {
            let team = game.teams.iter().find(|team| team.id == entry.team_id)?;
            Some((
                entry.team_id.clone(),
                f64::from(team.reputation),
                points_per_game(entry),
                entry.played,
            ))
        })
        .collect();
    let xy: Vec<(f64, f64)> = pairs.iter().map(|p| (p.1, p.2)).collect();
    let (_, slope, _, _) = fit(&xy);
    let slope = slope.max(0.0);
    let mean_x = xy.iter().map(|p| p.0).sum::<f64>() / xy.len().max(1) as f64;
    let mean_y = xy.iter().map(|p| p.1).sum::<f64>() / xy.len().max(1) as f64;
    pairs
        .into_iter()
        .map(|(club, reputation, ppg, played)| {
            let expected = mean_y + slope * (reputation - mean_x);
            (club, (ppg - expected) * f64::from(played))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// The player's manager
// ---------------------------------------------------------------------------------------------

/// One season of the player's manager, or the part of it they lasted.
#[derive(Default, Clone)]
struct UserSeason {
    target: Option<u32>,
    /// Sacked before the season ended: the table and the changes are as the board left them.
    partial: bool,
    position: u32,
    clubs: u32,
    points: u32,
    played: u32,
    won: u32,
    drawn: u32,
    lost: u32,
    above_fit: f64,
    objectives_met: usize,
    objectives: usize,
    start: u8,
    lowest: u8,
    /// Satisfaction gained or lost on days the club played a league match.
    match_change: i32,
    /// Satisfaction gained or lost on every other day (the weekly finance pressure).
    other_change: i32,
    at_league_end: u8,
    /// Satisfaction gained or lost at the rollover (the season-end objectives).
    season_end_change: Option<i32>,
}

impl UserSeason {
    fn starting_at(satisfaction: u8) -> Self {
        Self {
            start: satisfaction,
            lowest: satisfaction,
            ..Self::default()
        }
    }

    fn gap_to_target(&self) -> Option<i64> {
        self.target
            .map(|target| i64::from(self.position) - i64::from(target))
    }

    fn net_change(&self) -> i32 {
        self.match_change + self.other_change + self.season_end_change.unwrap_or(0)
    }
}

struct UserBoard {
    club: String,
    seasons: Vec<UserSeason>,
    current: UserSeason,
    played_this_season: u32,
    matches_before: u32,
    previous: u8,
    /// (league matches in charge, satisfaction after them)
    path: Vec<(u32, u8)>,
    /// (season, league matches in charge, warning stage reached)
    warnings: Vec<(u32, u32, u8)>,
    last_stage: u8,
}

impl UserBoard {
    fn new(club: &str, satisfaction: u8) -> Self {
        Self {
            club: club.to_string(),
            seasons: Vec::new(),
            current: UserSeason::starting_at(satisfaction),
            played_this_season: 0,
            matches_before: 0,
            previous: satisfaction,
            path: Vec::new(),
            warnings: Vec::new(),
            last_stage: 0,
        }
    }

    fn matches_in_charge(&self) -> u32 {
        self.matches_before + self.played_this_season
    }

    /// Credits the change since the last look to a league match, if the club played one, or else
    /// to the day.
    fn observe(&mut self, game: &Game) {
        let satisfaction = game.manager.satisfaction;
        let change = i32::from(satisfaction) - i32::from(self.previous);
        let played = league_of(game, &self.club)
            .and_then(|league| league.standings.iter().find(|e| e.team_id == self.club))
            .map_or(self.played_this_season, |entry| entry.played);
        if played > self.played_this_season {
            self.played_this_season = played;
            self.current.match_change += change;
            self.path.push((self.matches_in_charge(), satisfaction));
        } else {
            self.current.other_change += change;
        }
        self.current.lowest = self.current.lowest.min(satisfaction);
        self.previous = satisfaction;
    }

    fn record_table(&mut self, game: &Game) {
        let Some(league) = league_of(game, &self.club) else {
            return;
        };
        let finished = table(league);
        if let Some(index) = finished.iter().position(|e| e.team_id == self.club) {
            let entry = finished[index];
            self.current.position = index as u32 + 1;
            self.current.points = entry.points;
            self.current.played = entry.played;
            self.current.won = entry.won;
            self.current.drawn = entry.drawn;
            self.current.lost = entry.lost;
        }
        self.current.clubs = finished.len() as u32;
        self.current.above_fit = points_above_reputation_fit(game, league)
            .get(&self.club)
            .copied()
            .unwrap_or(0.0);
    }

    fn close_season(&mut self, after: u8) {
        self.current.season_end_change =
            Some(i32::from(after) - i32::from(self.current.at_league_end));
        self.seasons.push(std::mem::replace(
            &mut self.current,
            UserSeason::starting_at(after),
        ));
        self.matches_before += self.played_this_season;
        self.played_this_season = 0;
        self.previous = after;
    }
}

impl SeasonObserver for UserBoard {
    fn on_day_end(&mut self, game: &Game, season: u32, _day: u32) {
        if self.current.target.is_none() {
            self.current.target = game
                .board_objectives
                .iter()
                .find(|objective| objective.objective_type == ObjectiveType::LeaguePosition)
                .map(|objective| objective.target);
        }
        self.observe(game);
        let stage = game.manager.warning_stage;
        if stage > self.last_stage {
            self.warnings
                .push((season, self.matches_in_charge(), stage));
        }
        self.last_stage = stage;
    }

    fn on_before_rollover(&mut self, game: &Game, _season: u32) {
        self.record_table(game);
        self.current.objectives = game.board_objectives.len();
        self.current.objectives_met = game.board_objectives.iter().filter(|o| o.met).count();
        self.current.at_league_end = game.manager.satisfaction;
    }

    fn on_season_end(&mut self, game: &Game, _summary: &EndOfSeasonSummary, _season: u32) {
        self.close_season(game.manager.satisfaction);
        self.last_stage = game.manager.warning_stage;
    }
}

struct UserJob {
    seed: u64,
    league: RankedLeague,
    decile: usize,
}

struct Sacking {
    season: u32,
    /// `None`: at the rollover.
    day: Option<u32>,
    date: String,
    matches_in_charge: u32,
    satisfaction: u8,
}

struct UserRun {
    seed: u64,
    league: String,
    decile: usize,
    rank: usize,
    clubs: usize,
    club: String,
    board: UserBoard,
    sacking: Option<Sacking>,
    error: Option<String>,
}

/// What the run left when the board sacked the manager: the driver stops before telling the
/// observer about that day or that rollover, so the season is closed here from the game itself.
fn close_sacked_season(board: &mut UserBoard, game: &Game, day: Option<u32>) {
    match day {
        Some(_) => {
            board.observe(game);
            board.record_table(game);
            board.current.partial = true;
            board.current.at_league_end = game.manager.satisfaction;
            board.seasons.push(std::mem::take(&mut board.current));
        }
        None => board.close_season(game.manager.satisfaction),
    }
}

fn run_user(job: &UserJob) -> Option<UserRun> {
    let (rank, club) = job.league.club_in_decile(job.decile)?;
    let mut run = UserRun {
        seed: job.seed,
        league: job.league.name.clone(),
        decile: job.decile,
        rank,
        clubs: job.league.clubs.len(),
        club: club.to_string(),
        board: UserBoard::new(club, 0),
        sacking: None,
        error: None,
    };
    let mut game = match WorldSpec::gate(job.seed).with_user_club(club).build() {
        Ok(game) => game,
        Err(error) => {
            run.error = Some(error);
            return Some(run);
        }
    };
    run.board = UserBoard::new(club, game.manager.satisfaction);
    let options = RunOptions {
        keep_manager_employed: false,
        ..RunOptions::seasons(SEASONS)
    };
    match run_seasons(&mut game, options, &mut run.board) {
        Ok(_) => {}
        Err(HarnessError::ManagerLost { season, day }) => {
            close_sacked_season(&mut run.board, &game, day);
            run.sacking = Some(Sacking {
                season,
                day,
                date: game.clock.current_date.format("%Y-%m-%d").to_string(),
                matches_in_charge: run.board.matches_in_charge(),
                satisfaction: game.manager.satisfaction,
            });
        }
        Err(other) => run.error = Some(other.to_string()),
    }
    Some(run)
}

fn describe_season(index: usize, season: &UserSeason) -> String {
    let target = season
        .target
        .map_or_else(|| "-".to_string(), |target| target.to_string());
    let season_end = season
        .season_end_change
        .map_or_else(|| "-".to_string(), |change| format!("{change:+}"));
    format!(
        "S{}{} target {target} pos {}/{} W{} D{} L{} pts {} in {} vs-fit {:+.1} obj {}/{} sat start {} low {} end {} | change matches {:+} other {:+} season-end {season_end}",
        index + 1,
        if season.partial { " (sacked)" } else { "" },
        season.position,
        season.clubs,
        season.won,
        season.drawn,
        season.lost,
        season.points,
        season.played,
        season.above_fit,
        season.objectives_met,
        season.objectives,
        season.start,
        season.lowest,
        season.at_league_end,
        season.match_change,
        season.other_change,
    )
}

fn describe_sacking(sacking: Option<&Sacking>) -> String {
    sacking.map_or_else(
        || format!("kept the job through {SEASONS} seasons"),
        |s| {
            format!(
                "SACKED season {} {} on {} after {} league matches at satisfaction {}",
                s.season,
                s.day
                    .map_or_else(|| "at the rollover".to_string(), |d| format!("day {d}")),
                s.date,
                s.matches_in_charge,
                s.satisfaction
            )
        },
    )
}

fn print_user_run(run: &UserRun) {
    let header = format!(
        "seed {} {} decile {} rank {}/{} {}",
        run.seed,
        run.league,
        run.decile + 1,
        run.rank + 1,
        run.clubs,
        run.club
    );
    if let Some(error) = &run.error {
        println!("BOARD_USER {header}: RUN FAILED: {error}");
        return;
    }
    println!(
        "BOARD_USER {header} | {}",
        describe_sacking(run.sacking.as_ref())
    );
    for (index, season) in run.board.seasons.iter().enumerate() {
        println!(
            "BOARD_USER_SEASON {header} | {}",
            describe_season(index, season)
        );
    }
    let warnings: Vec<String> = run
        .board
        .warnings
        .iter()
        .map(|(season, matches, stage)| format!("S{season}@{matches}:stage{stage}"))
        .collect();
    let path: Vec<String> = run
        .board
        .path
        .iter()
        .map(|(matches, satisfaction)| format!("{matches}:{satisfaction}"))
        .collect();
    println!(
        "BOARD_USER_PATH {header} | warnings [{}] | satisfaction after each league match [{}]",
        warnings.join(" "),
        path.join(" "),
    );
}

fn mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        f64::NAN
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn mean_of<T>(items: &[T], value: impl Fn(&T) -> f64) -> f64 {
    mean(&items.iter().map(value).collect::<Vec<_>>())
}

/// A season of one run, and whether the board sacked the manager in it or at its end.
struct SeasonSeen<'a> {
    season: &'a UserSeason,
    sacked_in_it: bool,
}

fn seasons_seen(runs: &[UserRun]) -> Vec<SeasonSeen<'_>> {
    runs.iter()
        .filter(|run| run.error.is_none())
        .flat_map(|run| {
            let last = run.board.seasons.len();
            run.board
                .seasons
                .iter()
                .enumerate()
                .map(move |(index, season)| SeasonSeen {
                    season,
                    sacked_in_it: run.sacking.is_some() && index + 1 == last,
                })
        })
        .collect()
}

fn print_decile_summary(runs: &[UserRun]) {
    println!(
        "BOARD_USER_SUMMARY decile | runs | sacked by end of S1..S5 | median league matches at sacking | runs sacked while every finished season met the position target and any unfinished one was on course | mean vs-fit per full season (the passive manager's handicap) | per full season: mean position minus target, met target, mean change from matches / other days / season end"
    );
    for decile in 0..DECILES {
        let in_decile: Vec<&UserRun> = runs
            .iter()
            .filter(|run| run.decile == decile && run.error.is_none())
            .collect();
        let mut by_season = [0usize; SEASONS as usize];
        let mut sack_matches: Vec<u32> = Vec::new();
        for sacking in in_decile.iter().filter_map(|run| run.sacking.as_ref()) {
            for slot in by_season.iter_mut().skip(sacking.season as usize - 1) {
                *slot += 1;
            }
            sack_matches.push(sacking.matches_in_charge);
        }
        sack_matches.sort_unstable();
        let median = sack_matches
            .get(sack_matches.len() / 2)
            .map_or_else(|| "-".to_string(), u32::to_string);
        let on_course_yet_sacked = in_decile
            .iter()
            .filter(|run| {
                run.sacking.is_some()
                    && !run.board.seasons.is_empty()
                    && run
                        .board
                        .seasons
                        .iter()
                        .all(|s| s.gap_to_target().is_some_and(|gap| gap <= 0))
            })
            .count();
        let full: Vec<&UserSeason> = in_decile
            .iter()
            .flat_map(|run| run.board.seasons.iter())
            .filter(|s| !s.partial && s.target.is_some())
            .collect();
        let met = full
            .iter()
            .filter(|s| s.gap_to_target().is_some_and(|gap| gap <= 0))
            .count();
        println!(
            "BOARD_USER_SUMMARY decile {} | runs {} | sacked {by_season:?} | median {median} | on-course-yet-sacked {on_course_yet_sacked} | vs-fit {:+.1} | gap {:+.2}, met {met}/{}, change {:+.1} / {:+.1} / {:+.1}",
            decile + 1,
            in_decile.len(),
            mean_of(&full, |s| s.above_fit),
            mean_of(&full, |s| s.gap_to_target().unwrap_or(0) as f64),
            full.len(),
            mean_of(&full, |s| f64::from(s.match_change)),
            mean_of(&full, |s| f64::from(s.other_change)),
            mean_of(&full, |s| f64::from(s.season_end_change.unwrap_or(0))),
        );
    }
}

/// Seasons grouped by how the club did against what was asked of it, whatever its decile: what
/// the proposed pass bands are stated in.
fn print_bucket_summary(
    label: &str,
    seen: &[SeasonSeen<'_>],
    buckets: &[(&str, f64, f64)],
    measure: impl Fn(&UserSeason) -> Option<f64>,
) {
    println!(
        "BOARD_BY_{label} bucket | full seasons | sacked in or at the end of it | mean satisfaction at start | mean change from matches / other days / season end / net | mean W-D-L"
    );
    for (name, low, high) in buckets {
        let rows: Vec<&SeasonSeen<'_>> = seen
            .iter()
            .filter(|row| !row.season.partial)
            .filter(|row| measure(row.season).is_some_and(|value| (*low..*high).contains(&value)))
            .collect();
        let sacked = rows.iter().filter(|row| row.sacked_in_it).count();
        println!(
            "BOARD_BY_{label} {name} | {} | {sacked} | {:.1} | {:+.1} / {:+.1} / {:+.1} / {:+.1} | {:.1}-{:.1}-{:.1}",
            rows.len(),
            mean_of(&rows, |r| f64::from(r.season.start)),
            mean_of(&rows, |r| f64::from(r.season.match_change)),
            mean_of(&rows, |r| f64::from(r.season.other_change)),
            mean_of(&rows, |r| f64::from(
                r.season.season_end_change.unwrap_or(0)
            )),
            mean_of(&rows, |r| f64::from(r.season.net_change())),
            mean_of(&rows, |r| f64::from(r.season.won)),
            mean_of(&rows, |r| f64::from(r.season.drawn)),
            mean_of(&rows, |r| f64::from(r.season.lost)),
        );
    }
}

/// The seasons the board cut short: was the club on course for its target when it went?
fn print_partial_summary(seen: &[SeasonSeen<'_>]) {
    let rows: Vec<&SeasonSeen<'_>> = seen.iter().filter(|row| row.season.partial).collect();
    let on_course = rows
        .iter()
        .filter(|row| row.season.gap_to_target().is_some_and(|gap| gap <= 0))
        .count();
    println!(
        "BOARD_SACKED_MIDSEASON seasons {} | in or above the target place when sacked {on_course} | mean league matches played {:.1} | mean position minus target {:+.2} | mean vs-fit to date {:+.1} | mean change from matches {:+.1}, other days {:+.1}",
        rows.len(),
        mean_of(&rows, |r| f64::from(r.season.played)),
        mean_of(&rows, |r| r.season.gap_to_target().unwrap_or(0) as f64),
        mean_of(&rows, |r| r.season.above_fit),
        mean_of(&rows, |r| f64::from(r.season.match_change)),
        mean_of(&rows, |r| f64::from(r.season.other_change)),
    );
}

fn print_user_summary(runs: &[UserRun]) {
    print_decile_summary(runs);
    let seen = seasons_seen(runs);
    print_bucket_summary(
        "POSITION_MINUS_TARGET",
        &seen,
        &[
            ("3+ above", f64::MIN, -2.5),
            ("1-2 above", -2.5, -0.5),
            ("on target", -0.5, 0.5),
            ("1-2 below", 0.5, 2.5),
            ("3-5 below", 2.5, 5.5),
            ("6+ below", 5.5, f64::MAX),
        ],
        |s| s.gap_to_target().map(|gap| gap as f64),
    );
    print_bucket_summary(
        "POINTS_VS_FIT",
        &seen,
        &[
            ("under -10", f64::MIN, -10.0),
            ("-10 to -4", -10.0, -4.0),
            ("-4 to +4", -4.0, 4.0),
            ("+4 to +10", 4.0, 10.0),
            ("over +10", 10.0, f64::MAX),
        ],
        |s| Some(s.above_fit),
    );
    print_partial_summary(&seen);
}

// ---------------------------------------------------------------------------------------------
// The AI managers
// ---------------------------------------------------------------------------------------------

/// An AI manager who left his club mid-season.
struct AiDeparture {
    league: String,
    decile: usize,
    season: u32,
    date: String,
    /// His satisfaction when he went; `None` if he is no longer listed anywhere. A manager
    /// sacked and hired elsewhere the same day already shows his new board's 50.
    satisfaction: Option<u8>,
    /// Whether his board sacked him, read from the dismissal article the firing publishes (the
    /// only departure that publishes one), so a same-day appointment elsewhere cannot hide it.
    by_the_board: bool,
}

impl AiDeparture {
    fn by_the_board(&self) -> bool {
        self.by_the_board
    }
}

/// One club's finished league season.
struct ClubSeason {
    seed: u64,
    season: u32,
    league: String,
    club: String,
    reputation: f64,
    decile: usize,
    position: usize,
    points: u32,
    played: u32,
    above_fit: f64,
    /// What the club was at the season's start.
    start: ClubStart,
    league_id: String,
}

/// A club at the start of a season: the inputs a season expectation could read.
#[derive(Clone, Default)]
struct ClubStart {
    /// The game's one strength rule: the eleven it would field, rated in their slots.
    strength: f64,
    /// Mean OVR of its best eleven by OVR, and of its whole eligible squad.
    best_eleven: f64,
    squad: f64,
    /// Mean OVR of its 12th to 18th best players: the bench.
    bench: f64,
    /// Mean `staff_rating` of its staff, and of its best member.
    staff: f64,
    staff_best: f64,
    finance: i64,
    transfer_budget: i64,
    wage_budget: i64,
    /// Its last recorded season: league position and the table it was in.
    last_position: u32,
    last_competition: String,
}

fn club_starts(
    game: &Game,
    clubs: &HashMap<String, (String, usize)>,
) -> HashMap<String, ClubStart> {
    let strengths = ofm_core::catchup::club_strengths(game, clubs.keys().map(String::as_str));
    clubs
        .keys()
        .filter_map(|club| {
            let team = game.teams.iter().find(|team| &team.id == club)?;
            let mut ovrs: Vec<f64> = game
                .players
                .iter()
                .filter(|player| player.team_id.as_deref() == Some(club.as_str()))
                .map(|player| f64::from(player.ovr))
                .collect();
            ovrs.sort_by(|a, b| b.total_cmp(a));
            let mean = |values: &[f64]| {
                if values.is_empty() {
                    0.0
                } else {
                    values.iter().sum::<f64>() / values.len() as f64
                }
            };
            let staff: Vec<f64> = game
                .staff
                .iter()
                .filter(|member| member.team_id.as_deref() == Some(club.as_str()))
                .map(|member| f64::from(ofm_core::staff_rating::staff_rating(member)))
                .collect();
            let last = team.history.last();
            Some((
                club.clone(),
                ClubStart {
                    strength: strengths.get(club).copied().unwrap_or(0.0),
                    best_eleven: mean(&ovrs[..ovrs.len().min(11)]),
                    squad: mean(&ovrs),
                    bench: mean(&ovrs[ovrs.len().min(11)..ovrs.len().min(18)]),
                    staff: mean(&staff),
                    staff_best: staff.iter().copied().fold(0.0, f64::max),
                    finance: team.finance,
                    transfer_budget: team.transfer_budget,
                    wage_budget: team.wage_budget,
                    last_position: last.map_or(0, |record| record.league_position),
                    last_competition: last
                        .map(|record| record.competition_id.clone())
                        .unwrap_or_default(),
                },
            ))
        })
        .collect()
}

impl ClubSeason {
    fn points_per_game(&self) -> f64 {
        if self.played == 0 {
            0.0
        } else {
            f64::from(self.points) / f64::from(self.played)
        }
    }
}

#[derive(Default)]
struct AiBoard {
    seed: u64,
    /// club → (league name, decile)
    deciles: HashMap<String, (String, usize)>,
    managers: HashMap<String, Option<String>>,
    departures: Vec<AiDeparture>,
    /// decile → satisfaction of each AI manager at each season's end
    season_end: BTreeMap<usize, Vec<u8>>,
    /// (league, satisfaction) of each AI manager at each season's end
    season_end_by_league: Vec<(String, u8)>,
    club_seasons: Vec<ClubSeason>,
    /// The game date when the last day ended, which is the date of the day being processed now:
    /// the turn moves the clock on at the end of each day, before the observer sees it.
    day_being_processed: String,
    /// Each club as it started the current season.
    starts: HashMap<String, ClubStart>,
    /// One line per league match: season, table, both clubs' strength at the season's start, the
    /// score.
    matches: Vec<String>,
}

impl AiBoard {
    fn new(game: &Game, leagues: &[RankedLeague], seed: u64) -> Self {
        let mut deciles = HashMap::new();
        for league in leagues {
            for (rank, club) in league.clubs.iter().enumerate() {
                deciles.insert(club.clone(), (league.name.clone(), league.decile_of(rank)));
            }
        }
        let mut board = Self {
            seed,
            deciles,
            ..Self::default()
        };
        board.managers = board.snapshot(game);
        board.day_being_processed = game.clock.current_date.format("%Y-%m-%d").to_string();
        board.starts = club_starts(game, &board.deciles);
        board
    }

    fn snapshot(&self, game: &Game) -> HashMap<String, Option<String>> {
        game.teams
            .iter()
            .filter(|team| self.deciles.contains_key(&team.id))
            .map(|team| (team.id.clone(), team.manager_id.clone()))
            .collect()
    }

    fn user_manager_id(game: &Game) -> &str {
        if game.manager_id.is_empty() {
            &game.manager.id
        } else {
            &game.manager_id
        }
    }

    fn record_league(&mut self, game: &Game, league: &League, season: u32) {
        let above_fit = points_above_reputation_fit(game, league);
        let strength_of = |club: &str| self.starts.get(club).map_or(0.0, |start| start.strength);
        let matches: Vec<String> = league
            .fixtures
            .iter()
            .filter(|fixture| fixture.counts_for_league_standings())
            .filter_map(|fixture| {
                let result = fixture.result.as_ref()?;
                Some(format!(
                    "season {season} {} home {:.2} away {:.2} score {}-{}",
                    league.id,
                    strength_of(&fixture.home_team_id),
                    strength_of(&fixture.away_team_id),
                    result.home_goals,
                    result.away_goals,
                ))
            })
            .collect();
        self.matches.extend(matches);
        for (index, entry) in table(league).into_iter().enumerate() {
            let Some((_, decile)) = self.deciles.get(&entry.team_id) else {
                continue;
            };
            let Some(team) = game.teams.iter().find(|team| team.id == entry.team_id) else {
                continue;
            };
            self.club_seasons.push(ClubSeason {
                seed: self.seed,
                season,
                // The division the table belongs to this season, not the club's first one:
                // promotion and relegation move clubs between tables.
                league: league.name.clone(),
                club: entry.team_id.clone(),
                reputation: f64::from(team.reputation),
                decile: *decile,
                position: index + 1,
                points: entry.points,
                played: entry.played,
                above_fit: above_fit.get(&entry.team_id).copied().unwrap_or(0.0),
                start: self.starts.get(&entry.team_id).cloned().unwrap_or_default(),
                league_id: league.id.clone(),
            });
        }
    }
}

impl SeasonObserver for AiBoard {
    fn on_day_end(&mut self, game: &Game, season: u32, _day: u32) {
        let now = self.snapshot(game);
        let user = Self::user_manager_id(game);
        for (club, before) in &self.managers {
            let Some(before) = before else { continue };
            if before == user || now.get(club).is_some_and(Option::is_some) {
                continue;
            }
            let satisfaction = game
                .managers
                .iter()
                .chain(game.retired_managers.iter())
                .find(|manager| &manager.id == before)
                .map(|manager| manager.satisfaction);
            let (league, decile) = &self.deciles[club];
            let date = self.day_being_processed.clone();
            let dismissal = format!("managerial_change_{club}_{date}");
            self.departures.push(AiDeparture {
                league: league.clone(),
                decile: *decile,
                season,
                by_the_board: game.news.iter().any(|article| article.id == dismissal),
                date,
                satisfaction,
            });
        }
        self.managers = now;
        self.day_being_processed = game.clock.current_date.format("%Y-%m-%d").to_string();
    }

    fn on_before_rollover(&mut self, game: &Game, season: u32) {
        let user = Self::user_manager_id(game).to_string();
        for manager in game.managers.iter().filter(|m| m.id != user) {
            let Some(club) = &manager.team_id else {
                continue;
            };
            if let Some((league, decile)) = self.deciles.get(club) {
                self.season_end_by_league
                    .push((league.clone(), manager.satisfaction));
                self.season_end
                    .entry(*decile)
                    .or_default()
                    .push(manager.satisfaction);
            }
        }
        for league in game
            .competitions
            .iter()
            .filter(|league| league.kind == CompetitionType::League)
        {
            self.record_league(game, league, season);
        }
    }

    fn on_season_end(&mut self, game: &Game, _summary: &EndOfSeasonSummary, _season: u32) {
        // Appointments over the summer are not mid-season departures.
        self.managers = self.snapshot(game);
        self.starts = club_starts(game, &self.deciles);
    }
}

/// The scope of the AI run: every club in full by default; `BOARD_AI_SCOPE=followed` gives what a
/// career gets, the player's own competitions in full and the rest settled by scoreline.
fn ai_scope() -> Scope {
    match std::env::var("BOARD_AI_SCOPE").as_deref() {
        Ok("followed") => Scope::Followed,
        _ => Scope::Everything,
    }
}

/// England and Portugal only: Argentina's split season is not at its end at England's rollover,
/// so its tables there are half-played.
fn run_ai(seed: u64) -> Result<AiBoard, String> {
    let mut game = WorldSpec::gate(seed).with_scope(ai_scope()).build()?;
    let leagues: Vec<RankedLeague> = ranked_leagues(&game)
        .into_iter()
        .filter(|league| USER_NATIONS.contains(&league.nation.as_str()))
        .collect();
    let mut board = AiBoard::new(&game, &leagues, seed);
    run_seasons(&mut game, RunOptions::seasons(SEASONS), &mut board)
        .map_err(|error| error.to_string())?;
    Ok(board)
}

fn print_ai(seed: u64, board: &AiBoard) {
    for departure in &board.departures {
        println!(
            "BOARD_AI_DEPARTURE seed {seed} {} decile {} season {} on {} satisfaction {:?} {}",
            departure.league,
            departure.decile + 1,
            departure.season,
            departure.date,
            departure.satisfaction,
            if departure.by_the_board() {
                "sacked"
            } else {
                "other vacancy"
            },
        );
    }
    for line in &board.matches {
        println!("BOARD_MATCH seed {seed} {line}");
    }
    for (league, satisfaction) in &board.season_end_by_league {
        println!("BOARD_AI_SEASON_END seed {seed} {league} satisfaction {satisfaction}");
    }
    for row in &board.club_seasons {
        println!(
            "BOARD_CLUB_SEASON seed {seed} season {} {} {} {} reputation {:.0} decile {} position {} points {} played {} vs-fit {:+.2} | strength {:.2} best11 {:.2} squad {:.2} bench {:.2} staff {:.1} staffbest {:.0} finance {} transfer {} wage {} last {}@{}",
            row.season,
            row.league,
            row.league_id,
            row.club,
            row.reputation,
            row.decile + 1,
            row.position,
            row.points,
            row.played,
            row.above_fit,
            row.start.strength,
            row.start.best_eleven,
            row.start.squad,
            row.start.bench,
            row.start.staff,
            row.start.staff_best,
            row.start.finance,
            row.start.transfer_budget,
            row.start.wage_budget,
            row.start.last_position,
            row.start.last_competition,
        );
    }
}

fn print_ai_summary(boards: &[(u64, AiBoard)]) {
    println!("BOARD_AI_SUMMARY scope {:?}", ai_scope());
    println!(
        "BOARD_AI_SUMMARY decile | club-seasons | mid-season sackings by the board, other vacancies | sackings per club-season | AI satisfaction at season end: mean, share at or under 25 | mean vs-fit"
    );
    for decile in 0..DECILES {
        let club_seasons: Vec<&ClubSeason> = boards
            .iter()
            .flat_map(|(_, b)| b.club_seasons.iter())
            .filter(|c| c.decile == decile)
            .collect();
        let departures: Vec<&AiDeparture> = boards
            .iter()
            .flat_map(|(_, b)| b.departures.iter())
            .filter(|d| d.decile == decile)
            .collect();
        let sacked = departures.iter().filter(|d| d.by_the_board()).count();
        let satisfaction: Vec<f64> = boards
            .iter()
            .filter_map(|(_, b)| b.season_end.get(&decile))
            .flatten()
            .map(|s| f64::from(*s))
            .collect();
        let low = satisfaction.iter().filter(|s| **s <= 25.0).count();
        println!(
            "BOARD_AI_SUMMARY decile {} | {} | {sacked}, {} | {:.3} | {:.1}, {:.1}% | {:+.1}",
            decile + 1,
            club_seasons.len(),
            departures.len() - sacked,
            sacked as f64 / club_seasons.len().max(1) as f64,
            mean(&satisfaction),
            100.0 * low as f64 / satisfaction.len().max(1) as f64,
            mean_of(&club_seasons, |c| c.above_fit),
        );
    }
}

/// How well reputation and squad decile predict a club's points per game, per league, and the
/// scale of a season's points against the fit: what a per-match `k` multiplies.
fn print_fit_summary(boards: &[(u64, AiBoard)]) {
    let mut by_league: BTreeMap<&str, Vec<&ClubSeason>> = BTreeMap::new();
    for club_season in boards.iter().flat_map(|(_, b)| b.club_seasons.iter()) {
        by_league
            .entry(club_season.league.as_str())
            .or_default()
            .push(club_season);
    }
    println!(
        "BOARD_FIT league | club-seasons | ppg on reputation: slope per 100 reputation, residual ppg spread, R² | ppg on squad decile: slope per decile, residual ppg spread, R² | season points spread against the reputation fit | mean points between places 5 apart"
    );
    for (league, rows) in by_league {
        let on_reputation: Vec<(f64, f64)> = rows
            .iter()
            .map(|r| (r.reputation, r.points_per_game()))
            .collect();
        let on_decile: Vec<(f64, f64)> = rows
            .iter()
            .map(|r| (r.decile as f64, r.points_per_game()))
            .collect();
        let (_, rs, rspread, rr2) = fit(&on_reputation);
        let (_, ds, dspread, dr2) = fit(&on_decile);
        let games = mean_of(&rows, |r| f64::from(r.played));
        let season_spread = mean_of(&rows, |r| r.above_fit.powi(2)).sqrt();
        println!(
            "BOARD_FIT {league} | {} | {:+.3}, {rspread:.3}, {rr2:.3} | {ds:+.3}, {dspread:.3}, {dr2:.3} | {season_spread:.1} points over {games:.0} games | {:.1}",
            rows.len(),
            rs * 100.0,
            points_five_places_apart(&rows),
        );
    }
}

/// The mean points between a place and the place five below it, over every finished table.
fn points_five_places_apart(rows: &[&ClubSeason]) -> f64 {
    let mut tables: BTreeMap<(u64, u32), BTreeMap<usize, u32>> = BTreeMap::new();
    for row in rows {
        tables
            .entry((row.seed, row.season))
            .or_default()
            .insert(row.position, row.points);
    }
    let gaps: Vec<f64> = tables
        .values()
        .flat_map(|table| {
            table.iter().filter_map(|(position, points)| {
                let below = table.get(&(position + 5))?;
                Some(f64::from(*points) - f64::from(*below))
            })
        })
        .collect();
    mean(&gaps)
}

// ---------------------------------------------------------------------------------------------
// The run
// ---------------------------------------------------------------------------------------------

/// `BOARD_SEEDS` seeds (default 10: a decile is ten runs per league), from `BOARD_SEED_FIRST`
/// (default 1). Seeds 1–20 shaped the board's starting values, so a calibration names its own.
fn seeds() -> Vec<u64> {
    let read = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(default)
    };
    let first = read("BOARD_SEED_FIRST", 1);
    (first..first + read("BOARD_SEEDS", 10)).collect()
}

fn run_in_parallel<J: Sync, R: Send>(jobs: &[J], work: impl Fn(&J) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism()
        .map_or(4, usize::from)
        .min(jobs.len().max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = jobs.get(index) else { break };
                    let result = work(job);
                    results
                        .lock()
                        .expect("no worker panicked")
                        .push((index, result));
                }
            });
        }
    });
    let mut results = results.into_inner().expect("no worker panicked");
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

fn user_jobs(seeds: &[u64]) -> Vec<UserJob> {
    let mut jobs = Vec::new();
    for &seed in seeds {
        let game = WorldSpec::gate(seed).build().expect("the world builds");
        for league in ranked_leagues(&game)
            .into_iter()
            .filter(|league| USER_NATIONS.contains(&league.nation.as_str()))
        {
            println!(
                "BOARD_LEAGUE seed {seed} {} ({}) {} clubs, strongest squad first: {}",
                league.name,
                league.id,
                league.clubs.len(),
                league.clubs.join(" ")
            );
            for decile in 0..DECILES {
                jobs.push(UserJob {
                    seed,
                    league: league.clone(),
                    decile,
                });
            }
        }
    }
    jobs
}

/// Given the gate world (England's two divisions, Portugal, Argentina) on ten seeds,
/// When a career starts at one club per squad-strength decile of each English and Portuguese
///      league and plays five seasons with nothing holding the manager in the job, and, in a run
///      with every club simulated in full, every AI manager is watched for five seasons,
/// Then lines report, per decile and per result against the target, when the board sacks the
///      player's manager and what moved the satisfaction, and how often a board sacks an AI
///      manager mid-season.
#[test]
#[ignore = "measurement, run by hand in release mode"]
fn the_board_by_squad_rank() {
    let seeds = seeds();
    // `BOARD_SKIP_USER=1` runs only the AI half: the club-season rows, for offline fits.
    if std::env::var("BOARD_SKIP_USER").is_err() {
        let jobs = user_jobs(&seeds);
        let runs: Vec<UserRun> = run_in_parallel(&jobs, run_user)
            .into_iter()
            .flatten()
            .collect();
        for run in &runs {
            print_user_run(run);
        }
        print_user_summary(&runs);
    }

    let boards: Vec<(u64, AiBoard)> = run_in_parallel(&seeds, |seed| (*seed, run_ai(*seed)))
        .into_iter()
        .filter_map(|(seed, board)| match board {
            Ok(board) => Some((seed, board)),
            Err(error) => {
                println!("BOARD_AI seed {seed}: RUN FAILED: {error}");
                None
            }
        })
        .collect();
    for (seed, board) in &boards {
        print_ai(*seed, board);
    }
    print_ai_summary(&boards);
    print_fit_summary(&boards);
}
