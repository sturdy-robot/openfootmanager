//! A match forfeited by a side with nobody to field (#806).
//!
//! The kick-off gate tops a short club up from its academy and the free agents, so this takes a
//! world that has run out of players, which ordinary squad management exists to prevent. The day
//! still finishes: the match gets the score of a forfeit rather than staying scheduled in the past.
//! The season harness fails such a run, by its rule that a completed club match has a report.

use crate::game::Game;
use domain::league::{MatchResult, UnplayedReason};

/// The goals awarded to a side whose opponent has nobody to field.
const FORFEIT_GOALS: u8 = 3;

/// Gives fixture `idx` of the competition being played the score of a forfeit: 3-0 to the side that
/// can be fielded, 0-0 when neither can. In a knockout tie neither can play, the home side goes
/// through, as `MatchResult::advancing_is_home` has it for any level tie with no shootout.
///
/// No board judges it: a side with nobody has no Club OVR to set an expectation from (#1509). A
/// match both sides could play is left as it is, since then something else kept it from starting.
pub(super) fn settle_by_forfeit(game: &mut Game, idx: usize) {
    let Some((home, away)) = game
        .league
        .as_ref()
        .and_then(|league| league.fixtures.get(idx))
        .map(|fixture| (fixture.home_team_id.clone(), fixture.away_team_id.clone()))
    else {
        log::error!("[turn] fixture {idx} is not in the competition being played");
        return;
    };
    let (home_goals, away_goals) = match (can_be_fielded(game, &home), can_be_fielded(game, &away))
    {
        (true, true) => return,
        (true, false) => (FORFEIT_GOALS, 0),
        (false, true) => (0, FORFEIT_GOALS),
        (false, false) => (0, 0),
    };
    let Some(league) = game.league.as_mut() else {
        return;
    };
    let result = MatchResult {
        home_goals,
        away_goals,
        unplayed: Some(UnplayedReason::NoSideToField),
        ..MatchResult::default()
    };
    // No expectation is on the result, so no board moves.
    let _ = crate::settlement::settle_fixture(league, idx, (&home, &away), result);
}

/// Whether `club_id` has anybody to line up, by the pick kick-off makes.
fn can_be_fielded(game: &Game, club_id: &str) -> bool {
    let club = crate::match_day_eligibility::club_players(&game.players, club_id);
    !super::squad::match_day_selection(game, club_id, &club, None)
        .eleven
        .is_empty()
}
