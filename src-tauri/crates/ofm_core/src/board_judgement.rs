//! How a board reads each league match: the points its club took against the points the match was
//! expected to bring (#1509). One rule for the player's manager and every AI manager.
//!
//! A flat +2/-1/-3 a result lost satisfaction on average in every match, so a mid-table manager who
//! met his targets was sacked within two seasons. Measured against expectation, a club playing to
//! its level nets nothing over a season; an upset win gains more, and a favourite's loss costs
//! more.

use crate::game::Game;
use domain::league::{Fixture, FixtureStatus, League};
use domain::team::Team;

/// Satisfaction per league point above or below what was expected. Calibrated in the season
/// harness (`season-harness/tests/measure_board.rs`): a manager who meets expectations every
/// season is not sacked, and most who finish about five places (about 13 points) under them for
/// two seasons running are.
pub(crate) const SATISFACTION_PER_POINT: f64 = 1.25;

/// Points per game per point of reputation: the slope of the per-division reputation fit
/// (`reputation::expected_points_per_game`). The fit is drawn through a finished table; a match is
/// judged before the table exists, so the slope is the one the season harness measured on
/// finished first seasons: +0.21 points per game per 100 reputation in each of England's two
/// divisions and Portugal's (10 seeds, December 2026).
const POINTS_PER_GAME_PER_REPUTATION: f64 = 0.0021;

/// A division's points per game before it has played: 1.5 less half the share of drawn matches,
/// which the match engine puts near a quarter.
pub(crate) const OPENING_POINTS_PER_GAME: f64 = 1.37;

/// The points per game a club of `own_reputation` is expected to take over a season in a division
/// whose clubs average `division_mean_reputation`: what [`expected_points`] adds up to over a full
/// round of the division, before any match is played. The board sets its targets from it (#1510).
pub(crate) fn season_points_per_game(own_reputation: f64, division_mean_reputation: f64) -> f64 {
    (OPENING_POINTS_PER_GAME
        + POINTS_PER_GAME_PER_REPUTATION * (own_reputation - division_mean_reputation))
        .clamp(0.0, 3.0)
}

/// The points a club of `own_reputation` is expected to take from a league match against a club of
/// `opponent_reputation`, in a division of `clubs` clubs averaging `division_points_per_game`.
///
/// The `(clubs - 1) / clubs` share makes a club's expectation over a full round of the division
/// what the reputation line gives it: the division's average plus the slope times its distance
/// from the division's mean reputation.
pub(crate) fn expected_points(
    own_reputation: u32,
    opponent_reputation: u32,
    division_points_per_game: f64,
    clubs: usize,
) -> f64 {
    let share = if clubs > 1 {
        (clubs - 1) as f64 / clubs as f64
    } else {
        1.0
    };
    let gap = f64::from(own_reputation) - f64::from(opponent_reputation);
    (division_points_per_game + share * POINTS_PER_GAME_PER_REPUTATION * gap).clamp(0.0, 3.0)
}

/// The points a division's clubs took per game before each match day, from its completed league
/// fixtures.
///
/// A match is weighed against the average as it stood before kick-off, never as it stands now:
/// re-weighing earlier matches against a moved average would shift the running total the rounded
/// steps are taken from, and the steps would stop adding up to it. Only earlier days count, so the
/// order a day's matches are processed in changes nothing.
struct DivisionAverage<'a> {
    /// The dates of the division's counted league fixtures, earliest first.
    dates: Vec<&'a str>,
    /// The running total of the points both sides took, through each fixture of `dates`.
    points_through: Vec<u32>,
}

impl<'a> DivisionAverage<'a> {
    fn of(league: &'a League) -> Self {
        let mut played: Vec<(&str, u32)> = league
            .fixtures
            .iter()
            .filter(|fixture| counts(fixture))
            .filter_map(|fixture| {
                let result = fixture.result.as_ref()?;
                let points = table_points(result.home_goals, result.away_goals)
                    + table_points(result.away_goals, result.home_goals);
                Some((fixture.date.as_str(), points))
            })
            .collect();
        played.sort_by_key(|(date, _)| *date);
        let mut total = 0;
        let points_through = played
            .iter()
            .map(|(_, points)| {
                total += points;
                total
            })
            .collect();
        Self {
            dates: played.into_iter().map(|(date, _)| date).collect(),
            points_through,
        }
    }

    fn points_per_game_before(&self, date: &str) -> f64 {
        let fixtures = self.dates.partition_point(|played_on| *played_on < date);
        match fixtures.checked_sub(1) {
            None => OPENING_POINTS_PER_GAME,
            Some(last) => f64::from(self.points_through[last]) / (2 * fixtures) as f64,
        }
    }
}

fn counts(fixture: &Fixture) -> bool {
    fixture.status == FixtureStatus::Completed && fixture.counts_for_league_standings()
}

fn reputation_of(teams: &[Team], club: &str) -> Option<u32> {
    teams
        .iter()
        .find(|team| team.id == club)
        .map(|team| team.reputation)
}

/// The points `club` has taken above expectation from its completed league matches in `league`
/// played after `since` (a match on the day he took charge was played before it), leaving out the
/// fixture at `leave_out`.
fn points_above_expectation(
    league: &League,
    teams: &[Team],
    club: &str,
    since: Option<&str>,
    leave_out: Option<usize>,
) -> f64 {
    let division = DivisionAverage::of(league);
    let clubs = league.standings.len();
    let own = reputation_of(teams, club);
    league
        .fixtures
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != leave_out)
        .map(|(_, fixture)| fixture)
        .filter(|fixture| {
            counts(fixture) && since.is_none_or(|since| fixture.date.as_str() > since)
        })
        .filter_map(|fixture| {
            let result = fixture.result.as_ref()?;
            let (scored, conceded, opponent) = if fixture.home_team_id == club {
                (result.home_goals, result.away_goals, &fixture.away_team_id)
            } else if fixture.away_team_id == club {
                (result.away_goals, result.home_goals, &fixture.home_team_id)
            } else {
                return None;
            };
            let average = division.points_per_game_before(&fixture.date);
            let expected = match (own, reputation_of(teams, opponent)) {
                (Some(own), Some(opponent)) => expected_points(own, opponent, average, clubs),
                _ => average,
            };
            Some(match_points(scored, conceded) - expected)
        })
        .sum()
}

fn table_points(scored: u8, conceded: u8) -> u32 {
    match scored.cmp(&conceded) {
        std::cmp::Ordering::Greater => 3,
        std::cmp::Ordering::Equal => 1,
        std::cmp::Ordering::Less => 0,
    }
}

fn match_points(scored: u8, conceded: u8) -> f64 {
    f64::from(table_points(scored, conceded))
}

fn scaled(points_above_expectation: f64) -> i32 {
    (SATISFACTION_PER_POINT * points_above_expectation).round() as i32
}

/// What the league match at `fixture_index` of `league` moves the board of `club` by, for a manager
/// in charge since `since`.
///
/// The change is the step in the rounded running total, not the match's own rounded share, so a
/// season sums to its total exactly: satisfaction is whole points, and rounding each match on its
/// own would bring back a drift of several points a season.
pub(crate) fn satisfaction_change(
    league: &League,
    teams: &[Team],
    club: &str,
    fixture_index: usize,
    since: Option<&str>,
) -> i32 {
    let after = points_above_expectation(league, teams, club, since, None);
    let before = points_above_expectation(league, teams, club, since, Some(fixture_index));
    scaled(after) - scaled(before)
}

fn moved(satisfaction: u8, change: i32) -> u8 {
    (i32::from(satisfaction) + change).clamp(0, 100) as u8
}

/// The boards of both clubs of the league match at `fixture_index` of `game.league` answer it: the
/// player's manager's and any AI manager's, by the same rule.
pub(crate) fn judge_league_match(game: &mut Game, fixture_index: usize, clubs: [&str; 2]) {
    let Some(league) = game.league.as_ref() else {
        return;
    };
    let user_id = if game.manager_id.is_empty() {
        game.manager.id.clone()
    } else {
        game.manager_id.clone()
    };
    let mut changes: Vec<(Option<usize>, i32)> = Vec::new();
    for club in clubs {
        if game.manager.team_id.as_deref() == Some(club) {
            let since = crate::ai_hiring::took_charge_on(&game.manager);
            changes.push((
                None,
                satisfaction_change(league, &game.teams, club, fixture_index, since),
            ));
        }
        if let Some(index) = game
            .managers
            .iter()
            .position(|manager| manager.id != user_id && manager.team_id.as_deref() == Some(club))
        {
            let since = crate::ai_hiring::took_charge_on(&game.managers[index]);
            changes.push((
                Some(index),
                satisfaction_change(league, &game.teams, club, fixture_index, since),
            ));
        }
    }
    for (index, change) in changes {
        let manager = match index {
            None => &mut game.manager,
            Some(index) => &mut game.managers[index],
        };
        manager.satisfaction = moved(manager.satisfaction, change);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::league::{Fixture, FixtureCompetition, MatchResult};

    fn club(id: &str, reputation: u32) -> Team {
        let mut team = Team::new(
            id.to_string(),
            id.to_string(),
            id.to_string(),
            "Country".to_string(),
            "City".to_string(),
            "Stadium".to_string(),
            10_000,
        );
        team.reputation = reputation;
        team
    }

    fn division(clubs: &[&str]) -> League {
        let ids: Vec<String> = clubs.iter().map(|id| id.to_string()).collect();
        League::new("division".to_string(), "Division".to_string(), 1, &ids)
    }

    /// Plays a league match into `league`: the fixture completed and the table updated, as the
    /// turn leaves them. Returns the fixture's index.
    fn play(league: &mut League, date: &str, home: &str, away: &str, goals: (u8, u8)) -> usize {
        league.fixtures.push(Fixture {
            id: format!("{home}-{away}-{date}"),
            date: date.to_string(),
            home_team_id: home.to_string(),
            away_team_id: away.to_string(),
            competition: FixtureCompetition::League,
            status: FixtureStatus::Completed,
            result: Some(MatchResult {
                home_goals: goals.0,
                away_goals: goals.1,
                ..MatchResult::default()
            }),
            ..Fixture::default()
        });
        crate::competition_results::record_result(
            &mut league.standings,
            home,
            away,
            goals.0,
            goals.1,
        );
        league.fixtures.len() - 1
    }

    /// Given two clubs of equal reputation in a division averaging 1.4 points a game,
    /// When the match between them is weighed,
    /// Then each is expected to take the division's average.
    #[test]
    fn equals_are_expected_to_take_the_divisions_average() {
        assert!((expected_points(600, 600, 1.4, 20) - 1.4).abs() < 1e-9);
    }

    /// Given a club of reputation 800 against one of 400 in a 20-club division averaging 1.37,
    /// When the match is weighed from each side,
    /// Then the favourite is expected more than the average and the underdog less, by the same
    ///      amount, so the pair is expected twice the average between them.
    #[test]
    fn a_favourite_is_expected_more_than_its_underdog_by_the_same_margin() {
        let favourite = expected_points(800, 400, 1.37, 20);
        let underdog = expected_points(400, 800, 1.37, 20);

        assert!(
            favourite > 1.37 && underdog < 1.37,
            "{favourite} {underdog}"
        );
        assert!((favourite + underdog - 2.74).abs() < 1e-9);
    }

    /// Given two clubs of equal reputation that take turns to beat each other all season,
    /// When the board weighs each of one club's matches,
    /// Then a win and a loss each move it, and the season, at exactly the expected points, nets
    ///      nothing.
    #[test]
    fn a_season_at_exactly_the_expected_points_nets_nothing() {
        let teams = [club("a", 600), club("b", 600)];
        let mut league = division(&["a", "b"]);
        let mut changes = Vec::new();
        for round in 0..38u32 {
            let date = format!("2033-{:02}-{:02}", 8 + round / 28, 1 + round % 28);
            let goals = if round % 2 == 0 { (1, 0) } else { (0, 1) };
            let index = play(&mut league, &date, "a", "b", goals);
            changes.push(satisfaction_change(&league, &teams, "a", index, None));
        }

        assert!(changes.iter().any(|change| *change > 0), "{changes:?}");
        assert!(changes.iter().any(|change| *change < 0), "{changes:?}");
        assert_eq!(changes.iter().sum::<i32>(), 0, "{changes:?}");
    }

    /// Given four equals: a loses to b (1.37 expected, the division's opening average), c and d
    ///       then draw three times, and a draws with b (the average before it is 9 points in 8
    ///       games, 1.125)
    /// When the board weighs both of a's matches as they are played
    /// Then its changes add up to its running total rounded once: -1.37 then -0.125, -1.495
    ///      points, -1.87 satisfaction, so -2. The draws between c and d lower the average after
    ///      a's defeat; weighing that defeat again against the lower average would cost a a
    ///      third point for a draw that met expectations.
    #[test]
    fn a_falling_division_average_does_not_reweigh_matches_already_judged() {
        let teams = [
            club("a", 600),
            club("b", 600),
            club("c", 600),
            club("d", 600),
        ];
        let mut league = division(&["a", "b", "c", "d"]);
        let defeat = play(&mut league, "2033-08-01", "a", "b", (0, 1));
        let mut changes = vec![satisfaction_change(&league, &teams, "a", defeat, None)];
        for day in 2..=4u32 {
            play(&mut league, &format!("2033-08-{day:02}"), "c", "d", (0, 0));
        }
        let draw = play(&mut league, "2033-08-05", "a", "b", (1, 1));
        changes.push(satisfaction_change(&league, &teams, "a", draw, None));

        assert_eq!(changes, vec![-2, 0]);
    }

    /// Given a club that draws eight times with an equal while the rest of the division's matches
    ///       are all won, so the average it is weighed against moves before every draw (1.5, then
    ///       1.33 down towards 1.27)
    /// When the board weighs each draw (a third of a point or so under expectation)
    /// Then the season's changes add up to its 2.5 points under rounded once, -3, not to eight
    ///      rounded thirds: whole-point satisfaction does not drift.
    #[test]
    fn rounding_each_match_does_not_drift_over_a_season() {
        let teams = [
            club("a", 600),
            club("b", 600),
            club("c", 600),
            club("d", 600),
        ];
        let mut league = division(&["a", "b", "c", "d"]);
        let mut changes = Vec::new();
        for round in 0..8u32 {
            play(
                &mut league,
                &format!("2033-09-{:02}", 1 + 2 * round),
                "c",
                "d",
                (1, 0),
            );
            let index = play(
                &mut league,
                &format!("2033-09-{:02}", 2 + 2 * round),
                "a",
                "b",
                (1, 1),
            );
            changes.push(satisfaction_change(&league, &teams, "a", index, None));
        }

        assert_eq!(changes.iter().sum::<i32>(), -3, "{changes:?}");
        assert!(
            changes.iter().filter(|change| **change == 0).count() >= 5,
            "{changes:?}"
        );
    }

    /// Given an underdog (400) and a favourite (800),
    /// When the underdog wins the match between them, and, separately, the favourite wins it,
    /// Then the underdog's board gains more from its upset than the favourite's from its expected
    ///      win, and both gain.
    #[test]
    fn an_upset_win_gains_more_than_a_favourites_win() {
        let teams = [club("favourite", 800), club("underdog", 400)];
        let mut upset = division(&["favourite", "underdog"]);
        let index = play(&mut upset, "2033-08-10", "favourite", "underdog", (0, 1));
        let underdog_gain = satisfaction_change(&upset, &teams, "underdog", index, None);
        let mut expected = division(&["favourite", "underdog"]);
        let index = play(&mut expected, "2033-08-10", "favourite", "underdog", (1, 0));
        let favourite_gain = satisfaction_change(&expected, &teams, "favourite", index, None);

        assert!(
            underdog_gain > favourite_gain && favourite_gain > 0,
            "upset {underdog_gain}, expected win {favourite_gain}"
        );
    }

    /// Given a favourite (800) and an underdog (400),
    /// When the favourite loses the match between them, and, separately, the underdog loses it,
    /// Then the favourite's board takes the loss harder, and both lose satisfaction.
    #[test]
    fn a_favourites_loss_costs_more_than_an_underdogs_loss() {
        let teams = [club("favourite", 800), club("underdog", 400)];
        let mut upset = division(&["favourite", "underdog"]);
        let index = play(&mut upset, "2033-08-10", "favourite", "underdog", (0, 1));
        let favourite_loss = satisfaction_change(&upset, &teams, "favourite", index, None);
        let mut expected = division(&["favourite", "underdog"]);
        let index = play(&mut expected, "2033-08-10", "favourite", "underdog", (1, 0));
        let underdog_loss = satisfaction_change(&expected, &teams, "underdog", index, None);

        assert!(
            favourite_loss < underdog_loss && underdog_loss < 0,
            "favourite's loss {favourite_loss}, underdog's loss {underdog_loss}"
        );
    }

    /// Given a club that lost heavily before its manager took charge on 1 September and then won,
    /// When the board weighs the win,
    /// Then only the matches since he took charge count: the win moves it as a first match would.
    #[test]
    fn matches_before_the_manager_took_charge_do_not_count() {
        let teams = [club("a", 600), club("b", 600)];
        let mut league = division(&["a", "b"]);
        for day in 1..=5u32 {
            play(&mut league, &format!("2033-08-{day:02}"), "a", "b", (0, 3));
        }
        let index = play(&mut league, "2033-09-02", "a", "b", (2, 0));

        let since_he_arrived = satisfaction_change(&league, &teams, "a", index, Some("2033-09-01"));
        let total_since = points_above_expectation(&league, &teams, "a", Some("2033-09-01"), None);

        assert_eq!(since_he_arrived, scaled(total_since));
        assert!(since_he_arrived > 0);
    }
}
