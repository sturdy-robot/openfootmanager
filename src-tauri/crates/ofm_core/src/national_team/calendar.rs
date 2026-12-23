//! National fixtures share nations and called-up players; club calendars reserve their dates too.

mod tournaments;
pub(crate) use tournaments::{
    published_tournament_fixtures, settle_drawn_tournaments, settle_for_replay,
    settle_retained_calendar, settle_tournaments,
};

use super::INTERNATIONAL_FRIENDLY_COMPETITION_ID;
use crate::{
    calendar_booking::{MIN_GAP_DAYS, too_close},
    game::Game,
    knockout_dates::knockout_round_date,
};
use chrono::NaiveDate;
use domain::{
    league::{
        CompetitionType, Fixture, FixtureCompetition, FixtureStatus, Postponement, RescheduleReason,
    },
    national_team::NationalTeam,
};
use rand::Rng;
use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
std::thread_local! {
    static BOOKINGS_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static BOOKED_DATES: std::cell::RefCell<BTreeSet<NaiveDate>> = const { std::cell::RefCell::new(BTreeSet::new()) };
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Participant {
    Nation(String),
    Player(String),
}

struct Bookings<'a> {
    teams: &'a [NationalTeam],
    dates: BTreeMap<Participant, BTreeSet<NaiveDate>>,
}

impl<'a> Bookings<'a> {
    fn new(teams: &'a [NationalTeam]) -> Self {
        #[cfg(test)]
        BOOKINGS_BUILT.with(|count| count.set(count.get() + 1));
        Self {
            teams,
            dates: BTreeMap::new(),
        }
    }

    fn participants(&self, nation: &str) -> Vec<Participant> {
        std::iter::once(Participant::Nation(nation.to_string()))
            .chain(
                self.teams
                    .iter()
                    .filter(|team| team.id == nation)
                    .flat_map(|team| &team.squad_player_ids)
                    .cloned()
                    .map(Participant::Player),
            )
            .collect()
    }

    fn book(&mut self, home: &str, away: &str, date: NaiveDate) {
        #[cfg(test)]
        BOOKED_DATES.with(|dates| {
            dates.borrow_mut().insert(date);
        });
        for participant in self
            .participants(home)
            .into_iter()
            .chain(self.participants(away))
        {
            self.dates.entry(participant).or_default().insert(date);
        }
    }

    fn book_player(&mut self, player_id: &str, date: NaiveDate) {
        #[cfg(test)]
        BOOKED_DATES.with(|dates| {
            dates.borrow_mut().insert(date);
        });
        self.dates
            .entry(Participant::Player(player_id.to_string()))
            .or_default()
            .insert(date);
    }

    fn blocked(&self, home: &str, away: &str) -> BTreeSet<NaiveDate> {
        self.participants(home)
            .into_iter()
            .chain(self.participants(away))
            .filter_map(|participant| self.dates.get(&participant))
            .flat_map(|dates| dates.iter().copied())
            .collect()
    }

    fn is_free(&self, nation: &str, date: NaiveDate) -> bool {
        !self
            .blocked(nation, nation)
            .iter()
            .any(|other| too_close(date, *other))
    }
}

fn share_players(home: &NationalTeam, away: &NationalTeam) -> bool {
    home.squad_player_ids
        .iter()
        .any(|id| away.squad_player_ids.contains(id))
}

pub(super) fn draw_friendlies(
    teams: &[NationalTeam],
    window_dates: &[String],
    rng: &mut impl Rng,
) -> Vec<(usize, Fixture)> {
    let mut bookings = Bookings::new(teams);
    for fixture in teams.iter().flat_map(|team| &team.fixtures) {
        if let Ok(date) = NaiveDate::parse_from_str(&fixture.date, "%Y-%m-%d") {
            bookings.book(&fixture.home_team_id, &fixture.away_team_id, date);
        }
        // A postponed match still fills its original window; it must never be drawn twice.
        if let Some(original) = fixture
            .postponement
            .as_ref()
            .and_then(|p| NaiveDate::parse_from_str(&p.original_date, "%Y-%m-%d").ok())
        {
            bookings.book(&fixture.home_team_id, &fixture.away_team_id, original);
        }
    }
    let mut drawn = Vec::new();
    for (window, date_text) in window_dates.iter().enumerate() {
        let Ok(date) = NaiveDate::parse_from_str(date_text, "%Y-%m-%d") else {
            continue;
        };
        let mut eligible: Vec<_> = teams
            .iter()
            .enumerate()
            .filter(|(_, team)| {
                !team.squad_player_ids.is_empty() && bookings.is_free(&team.id, date)
            })
            .map(|(index, _)| index)
            .collect();
        eligible.sort_by(|a, b| teams[*a].id.cmp(&teams[*b].id));
        super::shuffle(&mut eligible, rng);
        while let Some(home_index) = eligible.pop() {
            let home = &teams[home_index];
            if !bookings.is_free(&home.id, date) {
                continue;
            }
            let Some(opponent) = eligible.iter().position(|index| {
                bookings.is_free(&teams[*index].id, date) && !share_players(home, &teams[*index])
            }) else {
                continue;
            };
            let away = &teams[eligible.remove(opponent)];
            drawn.push((
                home_index,
                Fixture {
                    id: format!("ntf-{date_text}-{}-{}", home.id, away.id),
                    competition_id: INTERNATIONAL_FRIENDLY_COMPETITION_ID.into(),
                    matchday: window as u32 + 1,
                    date: date_text.clone(),
                    home_team_id: home.id.clone(),
                    away_team_id: away.id.clone(),
                    competition: FixtureCompetition::InternationalNation,
                    ..Default::default()
                },
            ));
            bookings.book(&home.id, &away.id, date);
        }
    }
    drawn
}

/// The oldest date whose match can still affect one placed on `day` or later.
fn rest_horizon(day: NaiveDate) -> NaiveDate {
    day.checked_sub_days(chrono::Days::new(MIN_GAP_DAYS as u64))
        .unwrap_or(day)
}

/// The earliest day any of the matches being placed can land on. They are often months away, and
/// nothing older than their rest window can move them, so the season played so far need not be
/// booked: this runs three times a day.
fn earliest_placed<'f>(
    fixtures: impl Iterator<Item = &'f Fixture>,
    first_day: NaiveDate,
) -> NaiveDate {
    fixtures
        .filter_map(|fixture| NaiveDate::parse_from_str(&fixture.date, "%Y-%m-%d").ok())
        .min()
        .map_or(first_day, |earliest| earliest.max(first_day))
}

/// Bookings for matches placed on `earliest` or later; `first_day` is the first day still to be
/// played.
fn tournament_bookings(game: &Game, first_day: NaiveDate, earliest: NaiveDate) -> Bookings<'_> {
    let horizon = rest_horizon(earliest);
    let mut bookings = immutable_bookings(game, first_day, earliest);
    for competition in game
        .competitions
        .iter()
        .filter(|c| c.kind == CompetitionType::InternationalNation)
    {
        for fixture in competition
            .fixtures
            .iter()
            .filter(|f| f.status == FixtureStatus::Scheduled)
        {
            if let Ok(date) = NaiveDate::parse_from_str(&fixture.date, "%Y-%m-%d")
                && date >= horizon
            {
                bookings.book(&fixture.home_team_id, &fixture.away_team_id, date);
            }
        }
        // Reserve the finals' undrawn rounds too; a friendly must not claim their future dates.
        if let Some((first, last)) = crate::world_cup::finals_period(competition) {
            let first = first.max(horizon);
            for offset in 0..=(last - first).num_days() {
                for nation in &competition.participant_ids {
                    bookings.book(nation, nation, first + chrono::Duration::days(offset));
                }
            }
        }
    }
    bookings
}

/// The matches that can no longer move, for placing others on `earliest` or later; `first_day` is
/// the first day still to be played.
fn immutable_bookings(game: &Game, first_day: NaiveDate, earliest: NaiveDate) -> Bookings<'_> {
    let horizon = rest_horizon(earliest);
    let mut bookings = Bookings::new(&game.national_teams);
    for fixture in game
        .competitions
        .iter()
        .filter(|c| c.kind == CompetitionType::InternationalNation)
        .flat_map(|c| &c.fixtures)
        .chain(game.national_teams.iter().flat_map(|n| &n.fixtures))
        .filter(|f| f.status != FixtureStatus::Scheduled)
    {
        if let Ok(date) = NaiveDate::parse_from_str(&fixture.date, "%Y-%m-%d")
            && date >= horizon
        {
            bookings.book(&fixture.home_team_id, &fixture.away_team_id, date);
        }
    }
    book_immutable_club_appearances(game, first_day, horizon, &mut bookings);
    bookings
}

/// Club fixtures are immutable once started. Without full XI snapshots here, reserve the
/// called-up clubmates conservatively, including clubs from recent recorded moves. Unplayed
/// club fixtures still yield to international duty.
fn book_immutable_club_appearances(
    game: &Game,
    first_day: NaiveDate,
    horizon: NaiveDate,
    bookings: &mut Bookings<'_>,
) {
    // Moves are read from the first day's window, not from `horizon`: a match inside `horizon` can
    // have been played for a club the player left just before it.
    let since = rest_horizon(first_day).to_string();
    let through = first_day
        .max(game.clock.current_date.date_naive())
        .to_string();
    let called_up: BTreeSet<_> = game
        .national_teams
        .iter()
        .flat_map(|nation| nation.squad_player_ids.iter().map(String::as_str))
        .collect();
    let mut players_by_club: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for player in game
        .players
        .iter()
        .filter(|player| called_up.contains(player.id.as_str()))
    {
        let clubs: BTreeSet<_> = player
            .team_id
            .as_deref()
            .into_iter()
            .chain(
                player
                    .movement_history
                    .iter()
                    .filter(|movement| {
                        movement.date.as_str() >= since.as_str()
                            && movement.date.as_str() <= through.as_str()
                    })
                    .flat_map(|movement| {
                        [
                            movement.from_team_id.as_deref(),
                            movement.to_team_id.as_deref(),
                        ]
                        .into_iter()
                        .flatten()
                    }),
            )
            .collect();
        for club in clubs {
            players_by_club.entry(club).or_default().push(&player.id);
        }
    }
    for fixture in game
        .competitions
        .iter()
        .filter(|competition| competition.kind != CompetitionType::InternationalNation)
        .flat_map(|competition| &competition.fixtures)
        .filter(|fixture| fixture.status != FixtureStatus::Scheduled)
    {
        let Ok(date) = NaiveDate::parse_from_str(&fixture.date, "%Y-%m-%d") else {
            continue;
        };
        if date < horizon {
            continue;
        }
        for club in [&fixture.home_team_id, &fixture.away_team_id] {
            for player in players_by_club.get(club.as_str()).into_iter().flatten() {
                bookings.book_player(player, date);
            }
        }
    }
}

/// A friendly gives way to a tournament or an earlier published friendly, retaining its identity.
/// Planning is read-only; applying it afterwards avoids invalidating the bookings while settling.
pub(crate) fn settle_friendlies(game: &mut Game, first_day: NaiveDate) -> usize {
    let moves = friendly_moves(game, first_day);
    let moved = moves.len();
    for (team_index, fixture_index, date) in moves {
        let fixture = &mut game.national_teams[team_index].fixtures[fixture_index];
        if fixture.postponement.is_none() {
            fixture.postponement = Some(Postponement {
                original_date: fixture.date.clone(),
                reason: RescheduleReason::InternationalWindow,
            });
        }
        fixture.date = date.to_string();
    }
    moved
}

fn friendly_moves(game: &Game, first_day: NaiveDate) -> Vec<(usize, usize, NaiveDate)> {
    let mut scheduled: Vec<_> = game
        .national_teams
        .iter()
        .enumerate()
        .flat_map(|(team_index, nation)| {
            nation
                .fixtures
                .iter()
                .enumerate()
                .filter(|(_, fixture)| fixture.status == FixtureStatus::Scheduled)
                .map(move |(fixture_index, fixture)| (team_index, fixture_index, fixture))
        })
        .collect();
    if scheduled.is_empty() {
        return Vec::new();
    }
    let earliest = earliest_placed(scheduled.iter().map(|(_, _, fixture)| *fixture), first_day);
    let mut bookings = tournament_bookings(game, first_day, earliest);
    scheduled.sort_by_key(|(_, _, fixture)| (&fixture.date, &fixture.id));
    let mut moves = Vec::new();
    for (team_index, fixture_index, fixture) in scheduled {
        let Ok(original) = NaiveDate::parse_from_str(&fixture.date, "%Y-%m-%d") else {
            continue;
        };
        let blocked = bookings.blocked(&fixture.home_team_id, &fixture.away_team_id);
        let Some(date) =
            knockout_round_date(original.max(first_day), None, 0, &BTreeSet::new(), &blocked)
        else {
            log::error!(
                "national friendly {} has no legal date inside the calendar search",
                fixture.id
            );
            continue;
        };
        bookings.book(&fixture.home_team_id, &fixture.away_team_id, date);
        if date != original {
            moves.push((team_index, fixture_index, date));
        }
    }
    moves
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::GameClock;
    use chrono::{TimeZone, Utc};
    use domain::league::{CompetitionScope, League, MatchResult};
    use domain::manager::Manager;

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2031, 6, day).unwrap()
    }

    fn fixture(id: &str, date: &str, status: FixtureStatus) -> Fixture {
        let result = (status == FixtureStatus::Completed).then(MatchResult::default);
        Fixture {
            id: id.into(),
            date: date.into(),
            home_team_id: "nt-a".into(),
            away_team_id: "nt-b".into(),
            competition_id: INTERNATIONAL_FRIENDLY_COMPETITION_ID.into(),
            competition: FixtureCompetition::InternationalNation,
            status,
            result,
            ..Default::default()
        }
    }

    fn game() -> Game {
        let clock = GameClock::new(Utc.with_ymd_and_hms(2031, 6, 10, 12, 0, 0).unwrap());
        let manager = Manager::new(
            "manager".into(),
            "A".into(),
            "B".into(),
            "1980-01-01".into(),
            "ENG".into(),
        );
        let mut game = Game::new(clock, manager, vec![], vec![], vec![], vec![]);
        for id in ["nt-a", "nt-b"] {
            let mut nation = NationalTeam::new(id.into(), id.into(), id.into(), None);
            nation.squad_player_ids.push(format!("player-{id}"));
            game.national_teams.push(nation);
        }
        game.national_teams[0].fixtures.push(fixture(
            "historical",
            "2020-01-01",
            FixtureStatus::Completed,
        ));
        game
    }

    /// Given retained historical friendlies and no Scheduled friendly,
    /// When a live match day finishes, then no national booking map is constructed.
    #[test]
    fn a_day_without_scheduled_friendlies_builds_no_bookings() {
        let mut game = game();
        BOOKINGS_BUILT.with(|count| count.set(0));
        drop(Bookings::new(&game.national_teams));
        assert_eq!(
            BOOKINGS_BUILT.with(|count| count.get()),
            1,
            "the counter observes a real booking construction"
        );
        BOOKINGS_BUILT.with(|count| count.set(0));
        crate::turn::finish_live_match_day(&mut game);
        assert_eq!(
            BOOKINGS_BUILT.with(|count| count.get()),
            0,
            "no Scheduled friendly needs bookings"
        );
        assert_eq!(game.national_teams[0].fixtures.len(), 1);
    }

    /// Given an upcoming friendly and historical national fixtures before and at the rest horizon,
    /// When it is settled, then only horizon-or-newer dates are booked and all history is retained.
    #[test]
    fn settlement_books_only_history_that_can_still_affect_rest() {
        let mut game = game();
        game.national_teams[0].fixtures.extend([
            fixture("horizon", "2031-06-08", FixtureStatus::Completed),
            fixture("recent", "2031-06-10", FixtureStatus::Completed),
            fixture("future", "2031-06-11", FixtureStatus::Scheduled),
        ]);
        let mut cup = League::new("continental".into(), "Continental".into(), 2019, &[]);
        cup.kind = CompetitionType::InternationalNation;
        cup.scope = CompetitionScope::Continental;
        cup.fixtures.push(fixture(
            "old-tournament",
            "2019-06-01",
            FixtureStatus::Completed,
        ));
        game.competitions.push(cup);
        BOOKED_DATES.with(|dates| dates.borrow_mut().clear());
        settle_friendlies(&mut game, day(11));
        let dates = BOOKED_DATES.with(|dates| dates.borrow().clone());
        assert!(dates.contains(&day(8)), "the horizon boundary is retained");
        assert!(
            dates.contains(&day(10)),
            "recent history still reserves rest"
        );
        assert!(
            dates.contains(&day(13)),
            "the upcoming friendly is actually settled"
        );
        assert!(
            !dates.contains(&NaiveDate::from_ymd_opt(2020, 1, 1).unwrap()),
            "old friendly history must not build bookings"
        );
        assert!(
            !dates.contains(&NaiveDate::from_ymd_opt(2019, 6, 1).unwrap()),
            "old tournament history must not build bookings"
        );
        assert_eq!(game.national_teams[0].fixtures.len(), 4);
        assert_eq!(game.competitions[0].fixtures.len(), 1);
    }

    /// Given a match played yesterday and a friendly still nine days away,
    /// When it is settled,
    /// Then it keeps its date and yesterday's match is not booked: it is out of the friendly's
    ///      rest window, and so is the whole season behind it.
    #[test]
    fn matches_older_than_the_next_friendlys_rest_window_are_not_booked() {
        let mut game = game();
        game.national_teams[0].fixtures.extend([
            fixture("yesterday", "2031-06-10", FixtureStatus::Completed),
            fixture("future", "2031-06-20", FixtureStatus::Scheduled),
        ]);
        BOOKED_DATES.with(|dates| dates.borrow_mut().clear());

        let moved = settle_friendlies(&mut game, day(11));

        assert_eq!(moved, 0);
        assert_eq!(
            BOOKED_DATES.with(|dates| dates.borrow().clone()),
            BTreeSet::from([day(20)])
        );
    }

    /// Given a called-up player who left a club on 8 June, a match that club played on the 10th,
    ///       and a friendly of his on the 12th,
    /// When it is settled from the 11th,
    /// Then it moves to the 13th: the match of the club he left still counts for him, although he
    ///      left before the friendly's own rest window opened.
    #[test]
    fn a_match_of_a_club_the_player_just_left_still_moves_his_friendly() {
        let mut game = game();
        let mut mover =
            crate::world::test_fixtures::player_at("player-nt-a", "new-club", "2033-06-30");
        mover
            .record_movement(domain::player::PlayerMovementEntry {
                date: "2031-06-08".into(),
                kind: domain::player::PlayerMovementKind::PermanentTransfer,
                from_team_id: Some("old-club".into()),
                from_team_name: None,
                to_team_id: Some("new-club".into()),
                to_team_name: None,
                fee: None,
                loan_end_date: None,
                contract: None,
                release_reason: None,
            })
            .unwrap();
        game.players.push(mover);
        let mut league = League::new("league".into(), "League".into(), 2031, &[]);
        league.fixtures.push(Fixture {
            home_team_id: "old-club".into(),
            away_team_id: "rival".into(),
            competition: FixtureCompetition::League,
            ..fixture("played", "2031-06-10", FixtureStatus::Completed)
        });
        game.competitions.push(league);
        game.national_teams[0].fixtures.push(fixture(
            "friendly",
            "2031-06-12",
            FixtureStatus::Scheduled,
        ));

        settle_friendlies(&mut game, day(11));

        assert_eq!(game.national_teams[0].fixtures[1].date, "2031-06-13");
    }
}
