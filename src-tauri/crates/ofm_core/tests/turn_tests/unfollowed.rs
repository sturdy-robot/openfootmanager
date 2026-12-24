//! A match in a competition the player does not follow is played like any other (#806). It is only
//! kept out of the news.

use domain::league::{FixtureStatus, MatchResult, UnplayedReason};
use ofm_core::game::Game;
use ofm_core::turn;

use super::live_match_day::game_with_a_second_competition;

const REPORT: &str = "report_fix2";
const ROUNDUP: &str = "roundup_league2_2025-06-15";
const STANDINGS: &str = "standings_league2_2025-06-15";

/// The user's own league, followed, and another with a match today, not followed.
fn game_with_an_unfollowed_match_today() -> Game {
    let mut game = game_with_a_second_competition();
    game.active_competition_ids = vec!["league1".to_string()];
    game
}

fn unfollowed_result(game: &Game) -> MatchResult {
    let league = game
        .competitions
        .iter()
        .find(|competition| competition.id == "league2")
        .expect("the unfollowed league");
    assert_eq!(league.fixtures[0].status, FixtureStatus::Completed);
    league.fixtures[0].result.clone().expect("a result")
}

fn appearances_at(game: &Game, team_id: &str) -> u32 {
    game.players
        .iter()
        .filter(|player| player.team_id.as_deref() == Some(team_id))
        .map(|player| player.stats.appearances)
        .sum()
}

fn assert_the_unfollowed_match_was_played(game: &Game) {
    assert!(unfollowed_result(game).report.is_some(), "a match report");
    for club in ["team3", "team4"] {
        assert!(appearances_at(game, club) >= 11, "{club}'s eleven appeared");
    }
}

fn has_article(game: &Game, id: &str) -> bool {
    game.news.iter().any(|article| article.id == id)
}

/// Given a match today in a league the player does not follow
/// When the day is processed
/// Then the match has a report and its players their appearances
#[test]
fn an_unfollowed_match_is_played_on_an_ordinary_day() {
    let mut game = game_with_an_unfollowed_match_today();

    turn::process_day(&mut game);

    assert_the_unfollowed_match_was_played(&game);
}

/// Given a match today in a league the player does not follow
/// When the player finishes a match of his own
/// Then the other match has a report and its players their appearances
#[test]
fn an_unfollowed_match_is_played_on_the_day_of_the_users_own() {
    let mut game = game_with_an_unfollowed_match_today();

    turn::finish_live_match_day(&mut game);

    assert_the_unfollowed_match_was_played(&game);
}

/// Given a match today in a league the player does not follow
/// When the day is processed
/// Then the news carries no report, round-up or table of it
#[test]
fn an_unfollowed_match_makes_no_news() {
    let mut game = game_with_an_unfollowed_match_today();

    turn::process_day(&mut game);

    assert!(unfollowed_result(&game).report.is_some());
    for id in [REPORT, ROUNDUP, STANDINGS] {
        assert!(!has_article(&game, id), "{id}");
    }
}

/// Given the same match in a league the player follows
/// When the day is processed
/// Then the news carries its report, round-up and table
#[test]
fn a_followed_match_makes_the_news() {
    let mut game = game_with_an_unfollowed_match_today();
    game.active_competition_ids.push("league2".to_string());

    turn::process_day(&mut game);

    for id in [REPORT, ROUNDUP, STANDINGS] {
        assert!(has_article(&game, id), "{id}");
    }
}

/// The day's unfollowed match, team3 at home to team4, after a day on which `without_players` have
/// nobody left and there is no free agent to sign.
fn day_with_nobody_at(without_players: &[&str]) -> Game {
    let mut game = game_with_an_unfollowed_match_today();
    game.players.retain(|player| {
        player
            .team_id
            .as_deref()
            .is_none_or(|club| !without_players.contains(&club))
    });
    turn::process_day(&mut game);
    game
}

fn assert_forfeited(game: &Game, score: (u8, u8)) {
    let result = unfollowed_result(game);
    assert_eq!((result.home_goals, result.away_goals), score);
    assert!(result.report.is_none());
    assert_eq!(result.unplayed, Some(UnplayedReason::NoSideToField));
}

fn unfollowed_points(game: &Game, club: &str) -> u32 {
    game.competitions
        .iter()
        .find(|competition| competition.id == "league2")
        .and_then(|league| league.standings.iter().find(|row| row.team_id == club))
        .map(|row| row.points)
        .expect("the club's row in the table")
}

/// Given a match today whose home side has nobody left
/// When the day is processed
/// Then the away side is given a 3-0 win and its points, and the result says why
#[test]
fn a_home_side_with_nobody_to_field_forfeits() {
    let game = day_with_nobody_at(&["team3"]);

    assert_forfeited(&game, (0, 3));
    assert_eq!(unfollowed_points(&game, "team3"), 0);
    assert_eq!(unfollowed_points(&game, "team4"), 3);
}

/// Given a match today whose away side has nobody left
/// When the day is processed
/// Then the home side is given a 3-0 win and its points
#[test]
fn an_away_side_with_nobody_to_field_forfeits() {
    let game = day_with_nobody_at(&["team4"]);

    assert_forfeited(&game, (3, 0));
    assert_eq!(unfollowed_points(&game, "team3"), 3);
    assert_eq!(unfollowed_points(&game, "team4"), 0);
}

/// Given a match today neither side has anybody left for
/// When the day is processed
/// Then it is a goalless draw, and the day still finishes
#[test]
fn a_match_neither_side_can_play_is_a_goalless_draw() {
    let game = day_with_nobody_at(&["team3", "team4"]);

    assert_forfeited(&game, (0, 0));
}
