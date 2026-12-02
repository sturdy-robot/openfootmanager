use crate::board_judgement::{OPENING_POINTS_PER_GAME, season_points_per_game};
use crate::end_of_season;
use crate::finances;
use crate::game::{BoardObjective, Game, ObjectiveType};
use chrono::Datelike;
use domain::league::{BerthRule, CompetitionType, FixtureStatus, League};
use domain::message::*;
use domain::team::Team;
use serde::Serialize;
use std::collections::HashMap;
use ts_rs::TS;

/// The exact league target the board will set after hiring, plus its translated description.
#[derive(Debug, Serialize, PartialEq, Eq, TS)]
pub struct OpeningExpectation {
    #[serde(default)]
    pub target_position: u32,
    #[serde(default)]
    pub label_key: String,
}

struct ObjectiveTargets {
    opening_expectation: OpeningExpectation,
    win_target: u32,
    goals_target: u32,
    finance_target: u32,
}

/// One standard deviation of a club's season points around what was expected of it: about 13
/// points over 38 games in each division the season harness measured (12.3 to 13.8,
/// `season-harness/tests/measure_board.rs`, December 2026). It grows with the root of the games.
const SEASON_POINTS_SPREAD_OVER_38_GAMES: f64 = 13.0;

/// The goals a club scores per league match: the shipped world plays about 2.9 a game
/// (`docs/MATCH_SIMULATION.md`, #1132).
const GOALS_PER_CLUB_PER_MATCH: f64 = 1.45;

/// Win and goal targets ask for nine tenths of what is expected, the slack the position target
/// gets from its one place.
const SHARE_OF_EXPECTATION_ASKED: f64 = 0.9;

/// Where the club at `club` of `points_per_game` is expected to finish over `matchdays`: first,
/// plus the chance each rival finishes above it. Strength decides a season only so far (#1524),
/// so even a division's strongest club is usually expected a few places below the top.
fn expected_finishing_position(points_per_game: &[f64], club: usize, matchdays: u32) -> f64 {
    let games = f64::from(matchdays);
    // The spread of the difference between two clubs' seasons.
    let spread =
        SEASON_POINTS_SPREAD_OVER_38_GAMES * (games / 38.0).sqrt() * std::f64::consts::SQRT_2;
    let own = points_per_game[club];
    1.0 + points_per_game
        .iter()
        .enumerate()
        .filter(|(rival, _)| *rival != club)
        .map(|(_, rival)| crate::seed::normal_cdf(games * (rival - own) / spread))
        .sum::<f64>()
}

impl ObjectiveTargets {
    /// `reputations` holds the club's own first, then every rival in its league table. `legs` is
    /// how many times each club meets every other: the season is `(n - 1) * legs` matches long,
    /// so a single round robin is judged on the matches it has (#1177).
    ///
    /// Each target asks for what the club's reputation leads its board to expect against these
    /// rivals (#1510), with some slack: its expected finishing place plus one, and nine tenths of
    /// its expected wins and goals.
    fn new(reputations: &[f64], legs: u32) -> Self {
        // A degenerate world can have a one-club table and no matchdays: the position target
        // stays inside the table and the win and goal targets are dropped.
        let league_size = (reputations.len() as u32).max(1);
        let total_matchdays = if league_size > 1 {
            (league_size - 1) * legs
        } else {
            0
        };
        let mean = reputations.iter().sum::<f64>() / f64::from(league_size);
        let points_per_game: Vec<f64> = reputations
            .iter()
            .map(|reputation| season_points_per_game(*reputation, mean))
            .collect();
        let own = points_per_game
            .first()
            .copied()
            .unwrap_or(OPENING_POINTS_PER_GAME);

        let expected_pos = if total_matchdays == 0 {
            1
        } else {
            let expected = expected_finishing_position(&points_per_game, 0, total_matchdays);
            // Only a club expected to finish first on average is asked for the title. Two clubs
            // cannot both be: each is the other's chance of finishing above it, so their expected
            // places add up to at least three.
            if expected < 1.5 {
                1
            } else {
                (expected.round() as u32 + 1).min(league_size)
            }
        };

        let asked_over_the_season = |per_match: f64| {
            if total_matchdays == 0 {
                0
            } else {
                ((SHARE_OF_EXPECTATION_ASKED * f64::from(total_matchdays) * per_match).floor()
                    as u32)
                    .max(1)
            }
        };
        // A division's points per game is three a win and one a draw for each of its clubs, so
        // its opening average implies its share of draws; a club's win share is what its
        // expected points leave once it draws as often as the division does.
        let draw_share = 3.0 - 2.0 * OPENING_POINTS_PER_GAME;
        let win_target = asked_over_the_season(((own - draw_share) / 3.0).max(0.0));
        let goals_target =
            asked_over_the_season(GOALS_PER_CLUB_PER_MATCH * own / OPENING_POINTS_PER_GAME);

        Self {
            opening_expectation: OpeningExpectation {
                target_position: expected_pos,
                label_key: expectation_label(expected_pos, league_size).into(),
            },
            win_target,
            goals_target,
            finance_target: 100,
        }
    }
}

fn expectation_label(target: u32, league_size: u32) -> &'static str {
    if target == 1 {
        "teamSelect.expectations.title"
    } else if target < league_size.div_ceil(2) {
        "teamSelect.expectations.topHalf"
    } else if target <= (3 * league_size).div_ceil(4) {
        "teamSelect.expectations.midTable"
    } else {
        "teamSelect.expectations.survival"
    }
}

fn target_earns_continental_place(game: &Game, league: &League, target: u32) -> bool {
    league.berths.iter().any(|berth| {
        let in_range = match berth.rule {
            BerthRule::PositionRange { from, to } => (from..=to).contains(&target),
            BerthRule::CupWinner | BerthRule::PlayoffWinner { .. } => false,
        };
        in_range
            && game.competitions_in_play().iter().any(|competition| {
                competition.id == berth.target
                    && competition.kind == CompetitionType::ContinentalClub
            })
    })
}

fn targets_for_club(game: &Game, team: &Team) -> ObjectiveTargets {
    let league = if game.competitions.is_empty() {
        game.league.as_ref()
    } else {
        game.club_competition_index(&team.id)
            .and_then(|index| game.competitions.get(index))
            .or_else(|| game.competitions.first())
    };
    // Hiring mirrors this competition. Targets and progress must refer to the same table,
    // including when a split-season country has more than one league table for the club.
    let legs = league.map_or(2, |league| {
        u32::from(crate::schedule::league_table_legs(league))
    });
    let mut targets = ObjectiveTargets::new(&table_reputations(game, league, team), legs);
    // Winning the title stays the stronger description, even when it also earns a berth.
    if targets.opening_expectation.target_position != 1
        && league.is_some_and(|league| {
            target_earns_continental_place(
                game,
                league,
                targets.opening_expectation.target_position,
            )
        })
    {
        targets.opening_expectation.label_key = "teamSelect.expectations.continental".into();
    }
    targets
}

/// The reputations of the clubs in `team`'s league table, its own first. A table of one club, or
/// none, falls back to the whole world; a listed club with no record counts at the table's
/// mean.
fn table_reputations(game: &Game, league: Option<&League>, team: &Team) -> Vec<f64> {
    let listed: Vec<&str> = league
        .map(|league| {
            if league.participant_ids.is_empty() {
                league
                    .standings
                    .iter()
                    .map(|entry| entry.team_id.as_str())
                    .collect()
            } else {
                league.participant_ids.iter().map(String::as_str).collect()
            }
        })
        .unwrap_or_default();
    let clubs: Vec<&str> = if listed.len() > 1 {
        listed
    } else {
        game.teams.iter().map(|club| club.id.as_str()).collect()
    };
    let rivals: Vec<Option<u32>> = clubs
        .into_iter()
        .filter(|club| *club != team.id)
        .map(|club| {
            game.teams
                .iter()
                .find(|rival| rival.id == club)
                .map(|rival| rival.reputation)
        })
        .collect();
    let known: Vec<u32> = std::iter::once(team.reputation)
        .chain(rivals.iter().flatten().copied())
        .collect();
    let mean = known
        .iter()
        .map(|reputation| f64::from(*reputation))
        .sum::<f64>()
        / known.len() as f64;
    std::iter::once(f64::from(team.reputation))
        .chain(
            rivals
                .into_iter()
                .map(|reputation| reputation.map_or(mean, f64::from)),
        )
        .collect()
}

pub(crate) fn opening_expectation(game: &Game, team: &Team) -> OpeningExpectation {
    targets_for_club(game, team).opening_expectation
}

fn board_message_id(season: u32) -> String {
    format!("board_objectives_{}", season)
}

fn build_objectives_message(
    targets: &ObjectiveTargets,
    season: u32,
    today: String,
) -> InboxMessage {
    let mut params = HashMap::new();
    params.insert("season".to_string(), season.to_string());
    params.insert(
        "expectedPos".to_string(),
        targets.opening_expectation.target_position.to_string(),
    );
    params.insert("winTarget".to_string(), targets.win_target.to_string());
    params.insert("goalsTarget".to_string(), targets.goals_target.to_string());
    params.insert(
        "financeTarget".to_string(),
        targets.finance_target.to_string(),
    );

    InboxMessage::new(
        board_message_id(season),
        "be.msg.boardObjectives.subject".to_string(),
        "be.msg.boardObjectives.body".to_string(),
        "be.sender.boardOfDirectors".to_string(),
        today,
    )
    .with_category(MessageCategory::BoardDirective)
    .with_priority(MessagePriority::High)
    .with_sender_role("Chairman")
    .with_i18n(
        "be.msg.boardObjectives.subject",
        "be.msg.boardObjectives.body",
        params,
    )
    .with_sender_i18n("be.sender.boardOfDirectors", "be.role.chairman")
}

fn satisfaction_delta(met_count: usize, total: usize) -> i8 {
    if met_count == total {
        15
    } else if met_count * 2 > total {
        5
    } else if met_count > 0 {
        -5
    } else {
        -15
    }
}

/// Generate board objectives for the current season.
/// Called at season start or when no objectives exist.
pub fn generate_objectives(game: &mut Game) {
    if !game.board_objectives.is_empty() {
        return;
    }

    let user_team_id = match &game.manager.team_id {
        Some(id) => id.clone(),
        None => return,
    };

    let team = match game.teams.iter().find(|t| t.id == user_team_id) {
        Some(t) => t,
        None => return,
    };

    let targets = targets_for_club(game, team);

    game.board_objectives = vec![
        BoardObjective {
            id: "obj_position".to_string(),
            description: "boardObjectives.objective.LeaguePosition".to_string(),
            target: targets.opening_expectation.target_position,
            objective_type: ObjectiveType::LeaguePosition,
            met: false,
        },
        BoardObjective {
            id: "obj_wins".to_string(),
            description: "boardObjectives.objective.Wins".to_string(),
            target: targets.win_target,
            objective_type: ObjectiveType::Wins,
            met: false,
        },
        BoardObjective {
            id: "obj_goals".to_string(),
            description: "boardObjectives.objective.GoalsScored".to_string(),
            target: targets.goals_target,
            objective_type: ObjectiveType::GoalsScored,
            met: false,
        },
        BoardObjective {
            id: "obj_finance".to_string(),
            description: "boardObjectives.objective.FinancialStability".to_string(),
            target: targets.finance_target,
            objective_type: ObjectiveType::FinancialStability,
            met: false,
        },
    ];

    // Send inbox message about objectives
    let today = game.clock.current_date.format("%Y-%m-%d").to_string();
    // The ledger, not the mailbox: a message the player deleted was still sent.
    // Borrowed, not cloned — the ledger is never pruned, so it only grows.
    let existing_ids = &game.emitted_events;
    let season = game
        .user_league()
        .map(|league| league.season)
        .unwrap_or_else(|| game.clock.current_date.year().max(0) as u32);
    let msg_id = board_message_id(season);
    if !existing_ids.contains(&msg_id) {
        let msg = build_objectives_message(&targets, season, today);
        crate::inbox::emit(game, msg);
    }
}

/// Update objective progress based on current standings. Called daily.
pub fn update_objective_progress(game: &mut Game) {
    let user_team_id = match &game.manager.team_id {
        Some(id) => id.clone(),
        None => return,
    };

    let league = match game.user_league() {
        Some(l) => l,
        None => return,
    };

    let standings = league.sorted_standings();
    let user_pos = standings
        .iter()
        .position(|s| s.team_id == user_team_id)
        .map(|i| (i + 1) as u32)
        .unwrap_or(99);
    let user_standing = standings.iter().find(|s| s.team_id == user_team_id);

    let league_complete = end_of_season::is_league_complete(league);

    // Count user goals from completed fixtures
    let user_goals: u32 = league
        .fixtures
        .iter()
        .filter(|f| f.status == FixtureStatus::Completed && f.result.is_some())
        .map(|f| {
            let r = f.result.as_ref().unwrap();
            if f.home_team_id == user_team_id {
                r.home_goals as u32
            } else if f.away_team_id == user_team_id {
                r.away_goals as u32
            } else {
                0
            }
        })
        .sum();

    let user_wins = user_standing.map(|s| s.won).unwrap_or(0);
    let finance_snapshot = finances::team_finance_snapshot(game, &user_team_id);

    for obj in game.board_objectives.iter_mut() {
        obj.met = league_complete
            && match obj.objective_type {
                ObjectiveType::LeaguePosition => user_pos <= obj.target,
                ObjectiveType::Wins => user_wins >= obj.target,
                ObjectiveType::GoalsScored => user_goals >= obj.target,
                ObjectiveType::FinancialStability => {
                    finance_snapshot.as_ref().is_some_and(|snapshot| {
                        !snapshot.currently_in_debt
                            && finances::wage_bill_against_percent(
                                snapshot.annual_wage_bill,
                                snapshot.weekly_wage_budget,
                                obj.target,
                            ) != std::cmp::Ordering::Greater
                    })
                }
            };
    }
}

/// Evaluate objectives at end of season. Returns satisfaction delta.
pub fn evaluate_objectives(game: &Game) -> i8 {
    if game.board_objectives.is_empty() {
        return 0;
    }
    let met_count = game.board_objectives.iter().filter(|o| o.met).count();
    let total = game.board_objectives.len();

    satisfaction_delta(met_count, total)
}

#[cfg(test)]
mod tests {
    use super::{evaluate_objectives, generate_objectives, update_objective_progress};
    use crate::clock::GameClock;
    use crate::game::{BoardObjective, Game, ObjectiveType};
    use chrono::{TimeZone, Utc};
    use domain::league::{
        CompetitionType, Fixture, FixtureCompetition, FixtureStatus, League, MatchResult,
        StandingEntry,
    };
    use domain::manager::Manager;
    use domain::message::{InboxMessage, MessageCategory, MessagePriority};
    use domain::player::{Player, PlayerAttributes, Position};
    use domain::team::Team;

    fn default_attrs() -> PlayerAttributes {
        PlayerAttributes {
            pace: 60,
            stamina: 60,
            strength: 60,
            agility: 60,
            passing: 60,
            shooting: 60,
            tackling: 60,
            dribbling: 60,
            defending: 60,
            positioning: 60,
            vision: 60,
            decisions: 60,
            composure: 60,
            aggression: 60,
            teamwork: 60,
            leadership: 60,
            handling: 30,
            reflexes: 30,
            aerial: 60,
        }
    }

    fn make_player(id: &str, team_id: &str, wage: u32) -> Player {
        let mut player = Player::new(
            id.to_string(),
            "Player".to_string(),
            "Player".to_string(),
            "1995-01-01".to_string(),
            "England".to_string(),
            Position::Forward,
            default_attrs(),
        );
        player.team_id = Some(team_id.to_string());
        player.stage_wage(wage);
        player
    }

    fn make_team(id: &str, name: &str, reputation: u32) -> Team {
        let mut team = Team::new(
            id.to_string(),
            name.to_string(),
            name.to_string(),
            "England".to_string(),
            "Testville".to_string(),
            "Test Ground".to_string(),
            20_000,
        );
        team.reputation = reputation;
        team
    }

    fn make_game(user_reputation: u32, season: u32, team_count: usize) -> Game {
        let clock = GameClock::new(Utc.with_ymd_and_hms(2025, 8, 1, 12, 0, 0).unwrap());
        let mut manager = Manager::new(
            "mgr1".to_string(),
            "Alex".to_string(),
            "Manager".to_string(),
            "1980-01-01".to_string(),
            "England".to_string(),
        );
        manager.hire("team1".to_string());

        let teams: Vec<Team> = (1..=team_count)
            .map(|idx| {
                make_team(
                    &format!("team{}", idx),
                    &format!("Team {}", idx),
                    if idx == 1 { user_reputation } else { 500 },
                )
            })
            .collect();
        let team_ids: Vec<String> = teams.iter().map(|team| team.id.clone()).collect();

        let mut game = Game::new(clock, manager, teams, vec![], vec![], vec![]);
        game.league = Some(League::new(
            "league1".to_string(),
            "Test League".to_string(),
            season,
            &team_ids,
        ));
        game
    }

    fn make_objective(
        id: &str,
        objective_type: ObjectiveType,
        target: u32,
        met: bool,
    ) -> BoardObjective {
        BoardObjective {
            id: id.to_string(),
            description: format!("Objective {}", id),
            target,
            objective_type,
            met,
        }
    }

    fn objective_by_id<'a>(game: &'a Game, id: &str) -> &'a BoardObjective {
        game.board_objectives
            .iter()
            .find(|objective| objective.id == id)
            .unwrap()
    }

    #[test]
    fn generate_objectives_creates_targets_and_board_message() {
        let mut game = make_game(800, 3, 4);

        generate_objectives(&mut game);

        assert_eq!(game.board_objectives.len(), 4);
        assert_eq!(objective_by_id(&game, "obj_position").target, 3);
        assert_eq!(
            objective_by_id(&game, "obj_position").description,
            "boardObjectives.objective.LeaguePosition"
        );
        assert_eq!(objective_by_id(&game, "obj_wins").target, 2);
        assert_eq!(
            objective_by_id(&game, "obj_wins").description,
            "boardObjectives.objective.Wins"
        );
        assert_eq!(objective_by_id(&game, "obj_goals").target, 10);
        assert_eq!(
            objective_by_id(&game, "obj_goals").description,
            "boardObjectives.objective.GoalsScored"
        );
        assert_eq!(objective_by_id(&game, "obj_finance").target, 100);
        assert_eq!(
            objective_by_id(&game, "obj_finance").description,
            "boardObjectives.objective.FinancialStability"
        );

        let message = game
            .messages
            .iter()
            .find(|message| message.id == "board_objectives_3")
            .unwrap();
        assert_eq!(message.category, MessageCategory::BoardDirective);
        assert_eq!(message.priority, MessagePriority::High);
        assert_eq!(message.sender_role, "Chairman");
        assert_eq!(
            message.subject_key.as_deref(),
            Some("be.msg.boardObjectives.subject")
        );
        assert_eq!(
            message.body_key.as_deref(),
            Some("be.msg.boardObjectives.body")
        );
        assert_eq!(
            message.sender_key.as_deref(),
            Some("be.sender.boardOfDirectors")
        );
        assert_eq!(message.sender_role_key.as_deref(), Some("be.role.chairman"));
        assert_eq!(message.i18n_params.get("season"), Some(&"3".to_string()));
        assert_eq!(
            message.i18n_params.get("expectedPos"),
            Some(&"3".to_string())
        );
        assert_eq!(message.i18n_params.get("winTarget"), Some(&"2".to_string()));
        assert_eq!(
            message.i18n_params.get("goalsTarget"),
            Some(&"10".to_string())
        );
        assert_eq!(
            message.i18n_params.get("financeTarget"),
            Some(&"100".to_string())
        );
    }

    #[test]
    fn generate_objectives_stays_feasible_for_a_single_team_world() {
        // League participant counts <= 1 fall back to the raw team count, which
        // can also be 1 in a degenerate world; targets must stay achievable
        // instead of demanding wins/goals from zero matchdays.
        let mut game = make_game(500, 1, 1);

        generate_objectives(&mut game);

        assert_eq!(objective_by_id(&game, "obj_position").target, 1);
        assert_eq!(objective_by_id(&game, "obj_wins").target, 0);
        assert_eq!(objective_by_id(&game, "obj_goals").target, 0);
    }

    #[test]
    fn generate_objectives_does_not_duplicate_existing_board_message() {
        let mut game = make_game(60, 2, 4);
        crate::inbox::emit(
            &mut game,
            InboxMessage::new(
                "board_objectives_2".to_string(),
                "Existing".to_string(),
                "Body".to_string(),
                "Board".to_string(),
                "2025-08-01".to_string(),
            )
            .with_category(MessageCategory::BoardDirective)
            .with_priority(MessagePriority::High),
        );

        generate_objectives(&mut game);

        assert_eq!(game.board_objectives.len(), 4);
        assert_eq!(
            game.messages
                .iter()
                .filter(|message| message.id == "board_objectives_2")
                .count(),
            1
        );
    }

    #[test]
    fn generate_objectives_does_not_resend_the_briefing_the_player_deleted() {
        let mut game = make_game(60, 2, 4);
        generate_objectives(&mut game);
        assert_eq!(game.messages.len(), 1);

        game.messages.clear();
        game.board_objectives.clear();
        generate_objectives(&mut game);

        assert!(game.messages.is_empty());
    }

    #[test]
    fn update_objective_progress_keeps_all_objectives_in_progress_until_league_completion() {
        let mut game = make_game(60, 1, 3);
        game.board_objectives = vec![
            make_objective("obj_position", ObjectiveType::LeaguePosition, 1, false),
            make_objective("obj_wins", ObjectiveType::Wins, 4, false),
            make_objective("obj_goals", ObjectiveType::GoalsScored, 6, false),
            make_objective("obj_finance", ObjectiveType::FinancialStability, 100, false),
        ];

        let mut league = game.league.clone().unwrap();
        league.standings = vec![
            StandingEntry {
                team_id: "team1".to_string(),
                played: 4,
                won: 4,
                drawn: 0,
                lost: 0,
                goals_for: 5,
                goals_against: 1,
                points: 12,
            },
            StandingEntry {
                team_id: "team2".to_string(),
                played: 5,
                won: 5,
                drawn: 0,
                lost: 0,
                goals_for: 9,
                goals_against: 2,
                points: 15,
            },
            StandingEntry {
                team_id: "team3".to_string(),
                played: 4,
                won: 1,
                drawn: 0,
                lost: 3,
                goals_for: 2,
                goals_against: 7,
                points: 3,
            },
        ];
        league.fixtures = vec![
            Fixture {
                id: "f1".to_string(),
                matchday: 1,
                date: "2025-08-01".to_string(),
                home_team_id: "team1".to_string(),
                away_team_id: "team2".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 2,
                    away_goals: 1,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
            Fixture {
                id: "f2".to_string(),
                matchday: 2,
                date: "2025-08-08".to_string(),
                home_team_id: "team3".to_string(),
                away_team_id: "team1".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 0,
                    away_goals: 3,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
        ];
        game.league = Some(league);

        update_objective_progress(&mut game);

        assert!(!objective_by_id(&game, "obj_position").met);
        assert!(!objective_by_id(&game, "obj_wins").met);
        assert!(!objective_by_id(&game, "obj_goals").met);
        assert!(!objective_by_id(&game, "obj_finance").met);
    }

    #[test]
    fn update_objective_progress_marks_every_objective_met_once_league_is_complete() {
        let mut game = make_game(60, 1, 2);
        game.board_objectives = vec![
            make_objective("obj_position", ObjectiveType::LeaguePosition, 1, false),
            make_objective("obj_wins", ObjectiveType::Wins, 2, false),
            make_objective("obj_goals", ObjectiveType::GoalsScored, 5, false),
            make_objective("obj_finance", ObjectiveType::FinancialStability, 100, false),
        ];
        game.teams
            .iter_mut()
            .find(|team| team.id == "team1")
            .unwrap()
            .wage_budget = 300_000;
        game.players.push(make_player("player-1", "team1", 220_000));

        let mut league = game.league.clone().unwrap();
        league.standings = vec![
            StandingEntry {
                team_id: "team1".to_string(),
                played: 2,
                won: 2,
                drawn: 0,
                lost: 0,
                goals_for: 5,
                goals_against: 1,
                points: 6,
            },
            StandingEntry {
                team_id: "team2".to_string(),
                played: 2,
                won: 0,
                drawn: 0,
                lost: 2,
                goals_for: 1,
                goals_against: 5,
                points: 0,
            },
        ];
        league.fixtures = vec![
            Fixture {
                id: "f1".to_string(),
                matchday: 1,
                date: "2025-08-01".to_string(),
                home_team_id: "team1".to_string(),
                away_team_id: "team2".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 2,
                    away_goals: 0,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
            Fixture {
                id: "f2".to_string(),
                matchday: 2,
                date: "2025-08-08".to_string(),
                home_team_id: "team2".to_string(),
                away_team_id: "team1".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 1,
                    away_goals: 3,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
        ];
        game.league = Some(league);

        update_objective_progress(&mut game);

        assert!(objective_by_id(&game, "obj_position").met);
        assert!(objective_by_id(&game, "obj_wins").met);
        assert!(objective_by_id(&game, "obj_goals").met);
        assert!(objective_by_id(&game, "obj_finance").met);
    }

    #[test]
    fn update_objective_progress_tracks_financial_stability_from_finance_snapshot_only_after_completion()
     {
        let mut game = make_game(60, 1, 2);
        game.board_objectives = vec![make_objective(
            "obj_finance",
            ObjectiveType::FinancialStability,
            100,
            false,
        )];
        game.teams
            .iter_mut()
            .find(|team| team.id == "team1")
            .unwrap()
            .wage_budget = 100_000;
        game.players.push(make_player("player-1", "team1", 220_000));

        update_objective_progress(&mut game);

        assert!(!objective_by_id(&game, "obj_finance").met);

        let mut league = game.league.clone().unwrap();
        league.standings = vec![
            StandingEntry {
                team_id: "team1".to_string(),
                played: 2,
                won: 2,
                drawn: 0,
                lost: 0,
                goals_for: 3,
                goals_against: 1,
                points: 6,
            },
            StandingEntry {
                team_id: "team2".to_string(),
                played: 2,
                won: 0,
                drawn: 0,
                lost: 2,
                goals_for: 1,
                goals_against: 3,
                points: 0,
            },
        ];
        league.fixtures = vec![
            Fixture {
                id: "f1".to_string(),
                matchday: 1,
                date: "2025-08-01".to_string(),
                home_team_id: "team1".to_string(),
                away_team_id: "team2".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 1,
                    away_goals: 0,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
            Fixture {
                id: "f2".to_string(),
                matchday: 2,
                date: "2025-08-08".to_string(),
                home_team_id: "team2".to_string(),
                away_team_id: "team1".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 1,
                    away_goals: 1,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
        ];
        game.league = Some(league);

        game.teams
            .iter_mut()
            .find(|team| team.id == "team1")
            .unwrap()
            .wage_budget = 300_000;

        update_objective_progress(&mut game);

        assert!(objective_by_id(&game, "obj_finance").met);
    }

    /// Plays out the two-club league `make_game(60, 1, 2)` builds: the user's club won it.
    fn finish_the_league(game: &mut Game) {
        let mut league = game.league.clone().unwrap();
        league.standings = vec![
            StandingEntry {
                team_id: "team1".to_string(),
                played: 2,
                won: 2,
                drawn: 0,
                lost: 0,
                goals_for: 3,
                goals_against: 1,
                points: 6,
            },
            StandingEntry {
                team_id: "team2".to_string(),
                played: 2,
                won: 0,
                drawn: 0,
                lost: 2,
                goals_for: 1,
                goals_against: 3,
                points: 0,
            },
        ];
        league.fixtures = vec![
            Fixture {
                id: "f1".to_string(),
                matchday: 1,
                date: "2025-08-01".to_string(),
                home_team_id: "team1".to_string(),
                away_team_id: "team2".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 1,
                    away_goals: 0,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
            Fixture {
                id: "f2".to_string(),
                matchday: 2,
                date: "2025-08-08".to_string(),
                home_team_id: "team2".to_string(),
                away_team_id: "team1".to_string(),
                competition: FixtureCompetition::League,
                status: FixtureStatus::Completed,
                result: Some(MatchResult {
                    home_goals: 1,
                    away_goals: 1,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            },
        ];
        game.league = Some(league);
    }

    /// The FinancialStability objective "wages within budget" at season end, for a club whose
    /// budget is its wage bill plus `headroom`.
    fn wages_within_budget_met_with(headroom: i64) -> bool {
        let mut game = make_game(60, 1, 2);
        game.board_objectives = vec![make_objective(
            "obj_finance",
            ObjectiveType::FinancialStability,
            100,
            false,
        )];
        game.players.push(make_player("player-1", "team1", 220_000));
        finish_the_league(&mut game);
        let bill = crate::finances::calc_wages(&game, "team1");
        game.teams
            .iter_mut()
            .find(|team| team.id == "team1")
            .unwrap()
            .wage_budget = bill + headroom;

        update_objective_progress(&mut game);

        objective_by_id(&game, "obj_finance").met
    }

    /// Given a club whose wage bill is exactly its budget at season end
    /// When the board's objectives are scored
    /// Then "wages within budget" is met
    #[test]
    fn wages_exactly_on_budget_meet_the_financial_stability_objective() {
        assert!(wages_within_budget_met_with(0));
    }

    /// Given a club whose wage bill is one over its budget at season end, a fraction of a percent
    /// the whole-number usage percentage cannot show
    /// When the board's objectives are scored
    /// Then "wages within budget" is not met: the club is over budget, as its finances say
    #[test]
    fn wages_one_over_budget_miss_the_financial_stability_objective() {
        assert!(!wages_within_budget_met_with(-1));
    }

    #[test]
    fn update_objective_progress_only_marks_league_position_met_after_all_fixtures_finish() {
        let mut game = make_game(80, 1, 4);
        game.board_objectives = vec![make_objective(
            "obj_position",
            ObjectiveType::LeaguePosition,
            1,
            false,
        )];

        let mut league = game.league.clone().unwrap();
        let fixture = |id: &str,
                       matchday: u32,
                       home_team_id: &str,
                       away_team_id: &str,
                       status: FixtureStatus,
                       score: Option<(u8, u8)>| {
            Fixture {
                id: id.to_string(),
                matchday,
                date: format!("2025-08-{:02}", matchday),
                home_team_id: home_team_id.to_string(),
                away_team_id: away_team_id.to_string(),
                competition: FixtureCompetition::League,
                status,
                result: score.map(|(home_goals, away_goals)| MatchResult {
                    home_goals,
                    away_goals,
                    home_scorers: vec![],
                    away_scorers: vec![],
                    report: None,
                    home_penalties: None,
                    away_penalties: None,
                }),
                ..Default::default()
            }
        };
        league.standings = vec![
            StandingEntry {
                team_id: "team1".to_string(),
                played: 6,
                won: 5,
                drawn: 1,
                lost: 0,
                goals_for: 12,
                goals_against: 3,
                points: 16,
            },
            StandingEntry {
                team_id: "team2".to_string(),
                played: 6,
                won: 3,
                drawn: 1,
                lost: 2,
                goals_for: 7,
                goals_against: 6,
                points: 10,
            },
            StandingEntry {
                team_id: "team3".to_string(),
                played: 6,
                won: 1,
                drawn: 2,
                lost: 3,
                goals_for: 4,
                goals_against: 8,
                points: 5,
            },
            StandingEntry {
                team_id: "team4".to_string(),
                played: 6,
                won: 0,
                drawn: 2,
                lost: 4,
                goals_for: 2,
                goals_against: 8,
                points: 2,
            },
        ];
        league.fixtures = vec![
            fixture(
                "f1",
                1,
                "team1",
                "team2",
                FixtureStatus::Completed,
                Some((2, 0)),
            ),
            fixture(
                "f2",
                2,
                "team3",
                "team4",
                FixtureStatus::Completed,
                Some((1, 0)),
            ),
            fixture(
                "f3",
                3,
                "team1",
                "team3",
                FixtureStatus::Completed,
                Some((3, 1)),
            ),
            fixture(
                "f4",
                4,
                "team2",
                "team4",
                FixtureStatus::Completed,
                Some((2, 1)),
            ),
            fixture(
                "f5",
                5,
                "team1",
                "team4",
                FixtureStatus::Completed,
                Some((2, 0)),
            ),
            fixture(
                "f6",
                6,
                "team2",
                "team3",
                FixtureStatus::Completed,
                Some((1, 1)),
            ),
            fixture(
                "f7",
                7,
                "team2",
                "team1",
                FixtureStatus::Completed,
                Some((0, 1)),
            ),
            fixture(
                "f8",
                8,
                "team4",
                "team3",
                FixtureStatus::Completed,
                Some((0, 0)),
            ),
            fixture(
                "f9",
                9,
                "team3",
                "team1",
                FixtureStatus::Completed,
                Some((0, 2)),
            ),
            fixture(
                "f10",
                10,
                "team4",
                "team2",
                FixtureStatus::Completed,
                Some((1, 2)),
            ),
            fixture(
                "f11",
                11,
                "team4",
                "team1",
                FixtureStatus::Completed,
                Some((1, 2)),
            ),
            fixture("f12", 12, "team3", "team2", FixtureStatus::Scheduled, None),
        ];
        game.league = Some(league.clone());

        update_objective_progress(&mut game);

        assert!(!objective_by_id(&game, "obj_position").met);

        league.fixtures[11].status = FixtureStatus::Completed;
        league.fixtures[11].result = Some(MatchResult {
            home_goals: 0,
            away_goals: 1,
            home_scorers: vec![],
            away_scorers: vec![],
            report: None,
            home_penalties: None,
            away_penalties: None,
        });
        game.league = Some(league);

        update_objective_progress(&mut game);

        assert!(objective_by_id(&game, "obj_position").met);
    }

    #[test]
    fn evaluate_objectives_distinguishes_some_met_from_majority_met() {
        let mut game = make_game(60, 1, 3);

        assert_eq!(evaluate_objectives(&game), 0);

        game.board_objectives = vec![
            make_objective("a", ObjectiveType::LeaguePosition, 1, true),
            make_objective("b", ObjectiveType::Wins, 1, false),
            make_objective("c", ObjectiveType::GoalsScored, 1, false),
        ];
        assert_eq!(evaluate_objectives(&game), -5);

        game.board_objectives = vec![
            make_objective("a", ObjectiveType::LeaguePosition, 1, true),
            make_objective("b", ObjectiveType::Wins, 1, true),
            make_objective("c", ObjectiveType::GoalsScored, 1, false),
        ];
        assert_eq!(evaluate_objectives(&game), 5);

        game.board_objectives = vec![
            make_objective("a", ObjectiveType::LeaguePosition, 1, true),
            make_objective("b", ObjectiveType::Wins, 1, true),
            make_objective("c", ObjectiveType::GoalsScored, 1, true),
        ];
        assert_eq!(evaluate_objectives(&game), 15);

        game.board_objectives = vec![
            make_objective("a", ObjectiveType::LeaguePosition, 1, true),
            make_objective("b", ObjectiveType::Wins, 1, true),
            make_objective("c", ObjectiveType::GoalsScored, 1, false),
            make_objective("d", ObjectiveType::GoalsScored, 1, false),
        ];
        assert_eq!(evaluate_objectives(&game), -5);

        game.board_objectives = vec![
            make_objective("a", ObjectiveType::LeaguePosition, 1, false),
            make_objective("b", ObjectiveType::Wins, 1, false),
            make_objective("c", ObjectiveType::GoalsScored, 1, false),
        ];
        assert_eq!(evaluate_objectives(&game), -15);
    }

    /// The objectives' wins and goals targets for a club of reputation 800 in a 20-club world
    /// whose league holds `league_size` of those clubs.
    fn wins_and_goals_in_a_league_of(league_size: usize) -> (u32, u32) {
        wins_and_goals_in_a_league_of_legs(league_size, None)
    }

    /// The win and goal targets of a club of reputation 800 in a league of `league_size` clubs,
    /// whose calendar stored `legs` when given.
    fn wins_and_goals_in_a_league_of_legs(league_size: usize, legs: Option<u8>) -> (u32, u32) {
        let mut game = make_game(800, 1, 20);
        let league_ids: Vec<String> = (1..=league_size).map(|idx| format!("team{idx}")).collect();
        let mut league = League::new(
            "league1".to_string(),
            "Test League".to_string(),
            1,
            &league_ids,
        );
        league.calendar = legs.map(|legs| domain::competition_calendar::CalendarMetadata {
            league_legs: Some(legs),
            ..Default::default()
        });
        game.league = Some(league);

        generate_objectives(&mut game);

        (
            objective_by_id(&game, "obj_wins").target,
            objective_by_id(&game, "obj_goals").target,
        )
    }

    /// Given a club of reputation 800 in a four-club league, in a world of twenty clubs
    /// When the board sets its objectives
    /// Then the targets come from the league's six matchdays (2 wins), not the world's 38
    #[test]
    fn generate_objectives_scales_targets_to_the_user_league_not_the_whole_world() {
        assert_eq!(wins_and_goals_in_a_league_of(4).0, 2);
    }

    /// Given a club of reputation 800 in a twenty-club league authored as a single round robin
    /// When the board sets its objectives
    /// Then the targets come from its 19 matches (9 wins, 35 goals), not a double round
    ///      robin's 38 (19 wins, 71 goals) (#1177)
    #[test]
    fn a_single_round_robins_targets_fit_its_matches() {
        assert_eq!(wins_and_goals_in_a_league_of_legs(20, Some(1)), (9, 35));
        assert_eq!(wins_and_goals_in_a_league_of_legs(20, Some(2)), (19, 71));
    }

    /// Given a club of reputation 800 whose league lists only itself, in a world of twenty clubs
    /// When the board sets its objectives
    /// Then a one-club league cannot set a season, so the targets fall back to the world's twenty
    ///      clubs, the same as a twenty-club league: 19 wins and 71 goals from 38 matchdays
    #[test]
    fn a_one_club_league_falls_back_to_the_world_team_count() {
        let twenty_clubs = wins_and_goals_in_a_league_of(20);

        assert_eq!(twenty_clubs, (19, 71));
        assert_eq!(wins_and_goals_in_a_league_of(1), twenty_clubs);
    }

    /// A game whose user club ("team1") plays in a league of clubs of these reputations, its own
    /// first.
    fn league_of_reputations(reputations: &[u32]) -> Game {
        let mut game = make_game(reputations[0], 1, reputations.len());
        for (team, reputation) in game.teams.iter_mut().zip(reputations) {
            team.reputation = *reputation;
        }
        game
    }

    fn position_target_of(reputations: &[u32], club: usize) -> u32 {
        let game = league_of_reputations(reputations);
        super::targets_for_club(&game, &game.teams[club])
            .opening_expectation
            .target_position
    }

    /// Clubs of 900, 880, 850 and 820, and sixteen from 700 down to 325 in steps of 25.
    fn four_clubs_of_800_or_more() -> Vec<u32> {
        [900, 880, 850, 820]
            .into_iter()
            .chain((0..16).map(|step| 700 - 25 * step))
            .collect()
    }

    /// Given a twenty-club league with four clubs of 800 or more
    /// When the board sets each club's position target
    /// Then no club is told to win it: the strongest is expected about 3rd and asked for 4th,
    ///      the next three for 5th, 5th and 6th (#1510: under fixed bands all four were)
    #[test]
    fn no_two_clubs_are_given_the_title() {
        let reputations = four_clubs_of_800_or_more();
        let targets: Vec<u32> = (0..4)
            .map(|club| position_target_of(&reputations, club))
            .collect();

        assert_eq!(targets, vec![4, 5, 5, 6]);
    }

    /// Given a club of 1000 in a league of nineteen clubs of 400
    /// When the board sets its position target
    /// Then it is expected to win the league (1.09th on average) and is asked to
    #[test]
    fn a_club_far_above_its_league_is_asked_for_the_title() {
        let mut reputations = vec![400; 20];
        reputations[0] = 1000;

        assert_eq!(position_target_of(&reputations, 0), 1);
    }

    /// Given twenty clubs spread evenly from 870 down to 300
    /// When the board sets the target of the club ranked 9th (630)
    /// Then it is expected about 9th and asked for 10th, a mid-table target
    #[test]
    fn the_ninth_club_of_twenty_gets_a_mid_table_target() {
        let reputations: Vec<u32> = (0..20).map(|step| 870 - 30 * step).collect();
        let game = league_of_reputations(&reputations);

        let expectation = super::targets_for_club(&game, &game.teams[8]).opening_expectation;

        assert_eq!(expectation.target_position, 10);
        assert_eq!(expectation.label_key, "teamSelect.expectations.midTable");
    }

    /// Given twenty clubs spread evenly from 870 down to 300
    /// When the board sets the win and goal targets of the 1st, the 10th (600) and the last
    /// Then each asks for nine tenths of what the club is expected over the 38 games, so they
    ///      fall with its standing: 19, 13 and 5 wins; 71, 50 and 27 goals
    #[test]
    fn win_and_goal_targets_follow_what_the_club_is_expected() {
        let reputations: Vec<u32> = (0..20).map(|step| 870 - 30 * step).collect();
        let game = league_of_reputations(&reputations);
        let targets: Vec<(u32, u32)> = [0, 9, 19]
            .into_iter()
            .map(|club| {
                let targets = super::targets_for_club(&game, &game.teams[club]);
                (targets.win_target, targets.goals_target)
            })
            .collect();

        assert_eq!(targets, vec![(19, 71), (13, 50), (5, 27)]);
    }

    /// Given a club of 800 in a four-club league whose three rivals have no club record
    /// When the board sets its position target
    /// Then the rivals count at the table's mean, so it is one of four equals: expected 2.5th
    ///      and asked for 4th, not handed the title over clubs it knows nothing about
    #[test]
    fn a_rival_without_a_record_counts_at_the_tables_average() {
        let mut game = make_game(800, 1, 4);
        game.teams.truncate(1);
        let team = game.teams[0].clone();

        assert_eq!(
            super::targets_for_club(&game, &team)
                .opening_expectation
                .target_position,
            4
        );
    }

    /// Given a twenty-club league
    /// When a position target is described
    /// Then 1st is the title, up to 9th the top half, 10th to 15th mid-table and below that
    ///      survival
    #[test]
    fn a_position_target_is_described_by_where_it_sits_in_the_table() {
        let labels: Vec<(u32, &str)> = [1, 2, 9, 10, 15, 16, 20]
            .into_iter()
            .map(|target| (target, super::expectation_label(target, 20)))
            .collect();

        assert_eq!(
            labels,
            vec![
                (1, "teamSelect.expectations.title"),
                (2, "teamSelect.expectations.topHalf"),
                (9, "teamSelect.expectations.topHalf"),
                (10, "teamSelect.expectations.midTable"),
                (15, "teamSelect.expectations.midTable"),
                (16, "teamSelect.expectations.survival"),
                (20, "teamSelect.expectations.survival"),
            ]
        );
    }

    fn a_cup_in_the_mirror(game: &mut Game) {
        let mut cup = League::new(
            "cup1".to_string(),
            "Cup".to_string(),
            1,
            &["team1".to_string(), "team2".to_string()],
        );
        cup.kind = CompetitionType::Cup;
        cup.standings.clear();
        game.league = Some(cup);
    }

    /// Given the user's league season 2036 in competitions and a cup of season 1 in the mirror
    /// When the board sets its objectives
    /// Then the briefing is for season 2036, never the cup the turn loop left in the slot
    #[test]
    fn board_objectives_are_keyed_on_the_users_league_season_not_the_mirror() {
        let mut game = make_game(800, 2036, 4);
        let league = game.league.take().expect("make_game builds a league");
        game.competitions = vec![league];
        a_cup_in_the_mirror(&mut game);

        generate_objectives(&mut game);

        let message = game
            .messages
            .iter()
            .find(|message| message.id.starts_with("board_objectives_"))
            .expect("a briefing");
        assert_eq!(message.id, "board_objectives_2036");
        assert_eq!(message.i18n_params.get("season"), Some(&"2036".to_string()));
    }

    fn played(
        id: &str,
        matchday: u32,
        date: &str,
        home: &str,
        away: &str,
        home_goals: u8,
        away_goals: u8,
    ) -> Fixture {
        Fixture {
            id: id.to_string(),
            matchday,
            date: date.to_string(),
            home_team_id: home.to_string(),
            away_team_id: away.to_string(),
            competition: FixtureCompetition::League,
            status: FixtureStatus::Completed,
            result: Some(MatchResult {
                home_goals,
                away_goals,
                home_scorers: vec![],
                away_scorers: vec![],
                report: None,
                home_penalties: None,
                away_penalties: None,
            }),
            ..Default::default()
        }
    }

    /// Given a finished domestic season in competitions where every target is met, and a cup with
    ///       no table sitting in the mirror
    /// When objective progress is updated
    /// Then every objective is met from the domestic table
    #[test]
    fn objective_progress_reads_the_users_league_not_a_cup_in_the_mirror() {
        let mut game = make_game(60, 1, 2);
        game.board_objectives = vec![
            make_objective("obj_position", ObjectiveType::LeaguePosition, 1, false),
            make_objective("obj_wins", ObjectiveType::Wins, 2, false),
            make_objective("obj_goals", ObjectiveType::GoalsScored, 5, false),
            make_objective("obj_finance", ObjectiveType::FinancialStability, 100, false),
        ];
        game.teams
            .iter_mut()
            .find(|team| team.id == "team1")
            .unwrap()
            .wage_budget = 300_000;
        game.players.push(make_player("player-1", "team1", 220_000));
        let mut league = game.league.take().expect("make_game builds a league");
        league.standings = vec![
            StandingEntry {
                team_id: "team1".to_string(),
                played: 2,
                won: 2,
                drawn: 0,
                lost: 0,
                goals_for: 5,
                goals_against: 1,
                points: 6,
            },
            StandingEntry {
                team_id: "team2".to_string(),
                played: 2,
                won: 0,
                drawn: 0,
                lost: 2,
                goals_for: 1,
                goals_against: 5,
                points: 0,
            },
        ];
        league.fixtures = vec![
            played("f1", 1, "2025-08-01", "team1", "team2", 2, 0),
            played("f2", 2, "2025-08-08", "team2", "team1", 1, 3),
        ];
        game.competitions = vec![league];
        a_cup_in_the_mirror(&mut game);

        update_objective_progress(&mut game);

        assert!(objective_by_id(&game, "obj_position").met);
        assert!(objective_by_id(&game, "obj_wins").met);
        assert!(objective_by_id(&game, "obj_goals").met);
        assert!(objective_by_id(&game, "obj_finance").met);
    }
}
