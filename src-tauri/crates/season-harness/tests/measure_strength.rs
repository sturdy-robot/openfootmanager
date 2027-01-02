//! #1525. One calendar per top flight. Results come from the archive because most
//! leagues have already renewed by the time the manager's season ends.

use std::collections::HashMap;

use domain::contract_ledger::ReleaseReason;
use domain::league::{Fixture, League};
use domain::player::{PlayerMovementEntry, PlayerMovementKind, SquadRole};
use ofm_core::club_rating::{Availability, club_ovr};
use ofm_core::end_of_season::{EndOfSeasonSummary, is_league_complete, season_has_started};
use ofm_core::game::Game;
use season_harness::debt::DebtLog;
use season_harness::distribution::distribution_report;
use season_harness::divisions::divisions;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::played::PlayedMatches;
use season_harness::worlds::{Scope, WorldSpec};

const YEARS: u32 = 10;

fn rating(game: &Game, club: &str) -> f64 {
    club_ovr(game, club, Availability::FullStrength)
        .unwrap_or_else(|| panic!("no full eleven for {club}"))
}

#[derive(Debug, PartialEq, Eq)]
enum Exit {
    Down,
    OtherMove,
    Expired,
    Retired,
}

fn departure(
    history: &[PlayerMovementEntry],
    at_close: usize,
    club: &str,
    reputation: impl Fn(&str) -> Option<u32>,
    seller: u32,
) -> Exit {
    for entry in &history[at_close..] {
        if entry.kind == PlayerMovementKind::Retired {
            return Exit::Retired;
        }
        if entry.from_team_id.as_deref() != Some(club) || !entry.kind.changes_where_he_plays() {
            continue;
        }
        if entry.release_reason == Some(ReleaseReason::Expired) {
            return Exit::Expired;
        }
        if entry.kind == PlayerMovementKind::PermanentTransfer
            && entry
                .to_team_id
                .as_deref()
                .and_then(&reputation)
                .is_some_and(|buyer| buyer < seller)
        {
            return Exit::Down;
        }
        return Exit::OtherMove;
    }
    Exit::OtherMove
}

fn promoted(old: &SquadRole, new: &SquadRole) -> bool {
    *old == SquadRole::Youth && *new == SquadRole::Senior
}

#[derive(Clone, Default)]
struct Summer {
    ageing: f64,
    other_skills: f64,
    youth: f64,
    moves: f64,
    down: f64,
    expired: f64,
    retired: f64,
    manager: f64,
    formation: f64,
    changed: bool,
}

impl Summer {
    fn total(&self) -> f64 {
        self.ageing
            + self.other_skills
            + self.youth
            + self.moves
            + self.down
            + self.expired
            + self.retired
            + self.manager
            + self.formation
    }

    fn print(&self, seed: u64, nation: &str, season: u32, club: &str) {
        println!(
            "SUMMER seed={seed} nation={nation} season={season} club={club} ageing={} other_skills={} youth={} moves={} down={} expired={} retired={} manager={} formation={} changed={}",
            self.ageing,
            self.other_skills,
            self.youth,
            self.moves,
            self.down,
            self.expired,
            self.retired,
            self.manager,
            self.formation,
            u8::from(self.changed)
        );
    }
}

// A one-club copy lets each intermediate squad use the game's actual slot
// selection and youth eligibility without changing the career or drawing again.
#[derive(Clone)]
struct Squad {
    view: Game,
    closing: f64,
    summer: Summer,
}

impl Squad {
    fn capture(game: &Game, club: &str) -> Self {
        let mut view = Game::new(
            game.clock.clone(),
            game.manager.clone(),
            vec![],
            vec![],
            vec![],
            vec![],
        );
        view.teams.push(
            game.teams
                .iter()
                .find(|t| t.id == club)
                .expect("champion")
                .clone(),
        );
        view.players.extend(
            game.players
                .iter()
                .filter(|p| p.team_id.as_deref() == Some(club))
                .cloned(),
        );
        Self {
            view,
            closing: rating(game, club),
            summer: Summer::default(),
        }
    }

    fn ovr(&self) -> f64 {
        rating(&self.view, &self.view.teams[0].id)
    }

    // Hold membership, youth status and formation fixed across annual development.
    fn update_skills(&mut self, game: &Game, annual: bool) {
        let before = self.ovr();
        for player in &mut self.view.players {
            if let Some(now) = game
                .players
                .iter()
                .find(|p| p.id == player.id && p.team_id == player.team_id)
            {
                player.attributes = now.attributes.clone();
            }
        }
        let change = self.ovr() - before;
        if annual {
            self.summer.ageing += change;
        } else {
            self.summer.other_skills += change;
        }
    }

    fn exits(&self, game: &Game) -> HashMap<String, Exit> {
        let team = &self.view.teams[0];
        let reputation = |id: &str| game.teams.iter().find(|t| t.id == id).map(|t| t.reputation);
        let mut exits = HashMap::new();
        for player in &self.view.players {
            let history = if let Some(now) = game.players.iter().find(|p| p.id == player.id) {
                if now.team_id == player.team_id {
                    continue;
                }
                &now.movement_history[..]
            } else {
                &game
                    .retired_players
                    .iter()
                    .find(|p| p.id == player.id)
                    .expect("retiree")
                    .movements[..]
            };
            exits.insert(
                player.id.clone(),
                departure(
                    history,
                    player.movement_history.len(),
                    &team.id,
                    reputation,
                    reputation(&team.id).expect("seller"),
                ),
            );
        }
        exits
    }

    fn remove(&mut self, exits: &HashMap<String, Exit>, kind: Exit) -> f64 {
        let before = self.ovr();
        self.view
            .players
            .retain(|p| exits.get(&p.id) != Some(&kind));
        self.ovr() - before
    }

    // An order or position change can affect the final selection. Only price it
    // after proving that no departure, arrival or change of skill was missed.
    fn reconcile(&mut self, game: &Game, club: &str) {
        let players: Vec<_> = game
            .players
            .iter()
            .filter(|p| p.team_id.as_deref() == Some(club))
            .collect();
        assert_eq!(players.len(), self.view.players.len());
        for player in &players {
            let seen = self
                .view
                .players
                .iter()
                .find(|p| p.id == player.id)
                .expect("summer entry");
            assert_eq!(seen.attributes, player.attributes);
            assert_eq!(seen.squad_role, player.squad_role);
        }
        let before = self.ovr();
        self.view.players = players.into_iter().cloned().collect();
        self.summer.other_skills += self.ovr() - before;
    }

    fn compare(mut self, game: &Game) -> Summer {
        self.update_skills(game, false);
        let exits = self.exits(game);
        let team = &self.view.teams[0];
        let now = game.teams.iter().find(|t| t.id == team.id).expect("club");
        let mut arrivals = Vec::new();
        let before = self.ovr();
        for player in game
            .players
            .iter()
            .filter(|p| p.team_id.as_ref() == Some(&now.id))
        {
            if let Some(old) = self.view.players.iter_mut().find(|p| p.id == player.id) {
                if promoted(&old.squad_role, &player.squad_role) {
                    old.squad_role = SquadRole::Senior;
                }
            } else {
                arrivals.push(player.clone());
            }
        }
        self.summer.youth = self.ovr() - before;
        // Add replacements first so that even a thin club has eleven throughout.
        let before = self.ovr();
        self.view.players.extend(arrivals);
        let incoming = self.ovr() - before;
        self.summer.moves = incoming + self.remove(&exits, Exit::OtherMove);
        self.summer.down = self.remove(&exits, Exit::Down);
        self.summer.expired = self.remove(&exits, Exit::Expired);
        self.summer.retired = self.remove(&exits, Exit::Retired);
        let before = self.ovr();
        self.summer.changed = self.view.teams[0].manager_id != now.manager_id;
        self.view.teams[0].formation.clone_from(&now.formation);
        let shape = self.ovr() - before;
        if self.summer.changed {
            self.summer.manager = shape;
        } else {
            self.summer.formation = shape;
        }
        self.reconcile(game, &now.id);
        let actual = rating(game, &now.id);
        assert!((self.closing + self.summer.total() - actual).abs() < 1e-8);
        self.summer
    }
}

#[derive(Default)]
struct Scores {
    games: u32,
    home: u32,
    goals: u32,
    edge: i32,
}

impl Scores {
    fn add(&mut self, home: u8, away: u8) {
        self.games += 1;
        self.goals += u32::from(home) + u32::from(away);
        self.home += u32::from(home > away);
        self.edge += 3 * (i32::from(home > away) - i32::from(home < away));
    }

    fn league<'a>(fixtures: impl IntoIterator<Item = &'a Fixture>) -> Self {
        let mut scores = Self::default();
        for fixture in fixtures {
            if fixture.counts_for_league_standings()
                && let Some(result) = &fixture.result
                && result.unplayed.is_none()
            {
                scores.add(result.home_goals, result.away_goals);
            }
        }
        scores
    }

    fn line(&self) -> String {
        format!(
            "matches={} goals={} home={} edge={}",
            self.games, self.goals, self.home, self.edge
        )
    }
}

/// How lopsided the matches were: how many were won by five, six, seven and eight or more, the
/// biggest win and the most goals of one side.
fn tails<'a>(fixtures: impl Iterator<Item = &'a Fixture>) -> String {
    let (mut games, mut by, mut margin, mut most) = (0, [0; 4], 0, 0);
    for result in fixtures.filter_map(|one| one.result.as_ref()) {
        if result.unplayed.is_some() {
            continue;
        }
        let won_by = result.home_goals.abs_diff(result.away_goals);
        games += 1;
        for (at_least, count) in (5..).zip(&mut by) {
            *count += u32::from(won_by >= at_least);
        }
        margin = margin.max(won_by);
        most = most.max(result.home_goals.max(result.away_goals));
    }
    format!(
        "matches={games} by5={} by6={} by7={} by8={} margin={margin} most={most}",
        by[0], by[1], by[2], by[3]
    )
}

type Ratings = HashMap<String, f64>;

fn ratings(game: &Game, clubs: &[String]) -> Ratings {
    clubs
        .iter()
        .map(|club| (club.clone(), rating(game, club)))
        .collect()
}

struct Edition {
    date: String,
    opening: Ratings,
    closing: Ratings,
    summer: Option<(String, Summer)>,
}

struct Flight {
    nation: String,
    first: u32,
    seasons: HashMap<u32, Edition>,
    holder: Option<Squad>,
}

impl Flight {
    fn watch(&mut self, game: &Game, league: &League, seed: u64) {
        let number = league.season;
        let year = number - self.first + 1;
        // A same-day renewal can replace the entire table before the observer runs.
        if number > self.first
            && let Some(last) = self.seasons.get_mut(&(number - 1))
            && last.closing.is_empty()
        {
            let edition = game
                .edition_archive
                .iter()
                .find(|e| e.is_edition_of(&league.id, number - 1))
                .expect("previous edition");
            last.closing = ratings(game, &edition.participant_ids);
            self.holder = Some(Squad::capture(game, &edition.champion_id));
        }
        if year > YEARS {
            return;
        }
        if let Some(current) = self.seasons.get_mut(&number)
            && season_has_started(league)
        {
            // A scheduled first match can move. Commit its snapshot only after play.
            if let Some((club, summer)) = current.summer.take() {
                summer.print(seed, &self.nation, year, &club);
                self.holder = None;
            }
            if current.closing.is_empty() && is_league_complete(league) {
                current.closing = ratings(game, &league.participant_ids);
                self.holder = Some(Squad::capture(game, &league.sorted_standings()[0].team_id));
            }
            return;
        }
        let date = game.clock.today().to_iso();
        if !league
            .fixtures
            .iter()
            .any(|f| f.date == date && f.counts_for_league_standings())
        {
            return;
        }
        assert!(
            !season_has_started(league),
            "missed first kick-off in {}",
            league.id
        );
        let summer = self.holder.as_ref().map(|previous| {
            (
                previous.view.teams[0].id.clone(),
                previous.clone().compare(game),
            )
        });
        self.seasons.insert(
            number,
            Edition {
                date,
                opening: ratings(game, &league.participant_ids),
                closing: Ratings::new(),
                summer,
            },
        );
    }

    fn print(&self, game: &Game, id: &str, seed: u64) {
        for year in 1..=YEARS {
            let number = self.first + year - 1;
            let measured = &self.seasons[&number];
            let frozen = game
                .edition_archive
                .iter()
                .find(|e| e.is_edition_of(id, number))
                .unwrap_or_else(|| panic!("missing {id} S{year}"));
            let first = frozen
                .fixtures
                .iter()
                .filter(|f| f.counts_for_league_standings())
                .map(|f| &f.date)
                .min();
            assert_eq!(first, Some(&measured.date));
            assert_eq!(frozen.standings[0].team_id, frozen.champion_id);
            let tag = format!("seed={seed} season={year} nation={}", self.nation);
            let scores = Scores::league(&frozen.fixtures);
            assert_eq!(scores.games, 380, "{tag}");
            println!("LEAGUE {tag} {}", scores.line());
            for (i, row) in frozen.standings.iter().enumerate() {
                let club = &row.team_id;
                println!(
                    "DIVISION_SEASON {tag} club={club} ovr={} close={} points={} games={} position={}",
                    measured.opening[club],
                    measured.closing[club],
                    row.points,
                    row.played,
                    i + 1
                );
            }
        }
    }
}

struct Watch {
    seed: u64,
    leagues: HashMap<String, Flight>,
    played: PlayedMatches,
    debt: DebtLog,
    last_year: Option<u32>,
    finishing: bool,
}

impl Watch {
    fn new(game: &Game, seed: u64) -> Self {
        let leagues: HashMap<_, _> = divisions(game)
            .into_iter()
            .filter(|d| d.tier == 1 && !matches!(d.nation.as_str(), "BR" | "AR"))
            .map(|d| {
                (
                    d.league.id.clone(),
                    Flight {
                        nation: d.nation,
                        first: d.league.season,
                        seasons: HashMap::new(),
                        holder: None,
                    },
                )
            })
            .collect();
        assert_eq!(leagues.len(), 14);
        Self {
            seed,
            leagues,
            played: PlayedMatches::default(),
            debt: DebtLog::default(),
            last_year: game.world_year.season,
            finishing: false,
        }
    }

    fn observe(&mut self, game: &Game) {
        for league in &game.competitions {
            if let Some(flight) = self.leagues.get_mut(&league.id) {
                flight.watch(game, league, self.seed);
            }
        }
    }

    fn annual(&mut self, game: &Game, after: bool) {
        for squad in self.leagues.values_mut().filter_map(|f| f.holder.as_mut()) {
            squad.update_skills(game, after && self.last_year != game.world_year.season);
        }
        self.last_year = game.world_year.season;
    }
}

impl SeasonObserver for Watch {
    fn on_day_end(&mut self, game: &Game, _: u32, _: u32) {
        self.observe(game);
    }

    fn on_before_rollover(&mut self, game: &Game, season: u32) {
        if self.finishing {
            return;
        }
        self.annual(game, false);
        self.debt.on_before_rollover(game, season);
        let new: Vec<&Fixture> = self.played.since_last(game).into_iter().collect();
        for league in [true, false] {
            println!(
                "TAILS seed={} season={season} league={league} {}",
                self.seed,
                tails(
                    new.iter()
                        .copied()
                        .filter(|one| one.counts_for_league_standings() == league)
                )
            );
        }
        let scores = Scores::league(new);
        println!("MATCH seed={} season={season} {}", self.seed, scores.line());
    }

    fn on_season_end(&mut self, game: &Game, summary: &EndOfSeasonSummary, season: u32) {
        if self.finishing {
            self.observe(game);
            return;
        }
        self.annual(game, true);
        self.debt.on_season_end(game, summary, season);
        let debt = self.debt.after_each_season.last().expect("debt");
        let world = distribution_report(game);
        println!(
            "BOOKS seed={} season={season} debt={} clubs={} free={} s={} a={} wonder={}",
            self.seed,
            debt.clubs_below_zero(),
            game.teams.len(),
            world.free_agents,
            world.club_senior_ovr_s_share,
            world.club_senior_ovr_a_share,
            world.wonderkid_share
        );
        self.observe(game);
    }
}

/// Given two shipped worlds, when each plays ten seasons, then the same top flights
/// supply ten complete editions each and each world supplies ten sets of checks.
#[test]
#[ignore = "ten seasons per world, release only"]
fn follow_champions() {
    let first: u64 = std::env::var("FIRST_SEED")
        .expect("FIRST_SEED")
        .parse()
        .expect("seed");
    std::thread::scope(|scope| {
        for seed in [first, first + 1] {
            scope.spawn(move || {
                let mut game = WorldSpec::shipped(seed)
                    .with_scope(Scope::Everything)
                    .build()
                    .expect("world");
                let mut watch = Watch::new(&game, seed);
                watch.observe(&game);
                run_seasons(&mut game, RunOptions::seasons(YEARS), &mut watch)
                    .expect("ten seasons");
                // A foreign league can still be waiting for its last cup tie.
                if watch.leagues.iter().any(|(id, flight)| {
                    !game
                        .edition_archive
                        .iter()
                        .any(|e| e.is_edition_of(id, flight.first + YEARS - 1))
                }) {
                    watch.finishing = true;
                    run_seasons(&mut game, RunOptions::seasons(1), &mut watch)
                        .expect("late editions");
                    println!("LATE seed={seed}");
                }
                for (id, flight) in &watch.leagues {
                    flight.print(&game, id, seed);
                }
                println!("DIVISION_DONE seed={seed}");
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Given an old release and a new sale, when summer starts after the release,
    /// then only the sale counts and it went down the ladder.
    #[test]
    fn an_old_expiry_does_not_hide_a_sale_to_a_smaller_club() {
        let history = [
            expiry(),
            PlayerMovementEntry {
                from_team_id: Some("alpha".into()),
                to_team_id: Some("beta".into()),
                ..PlayerMovementEntry::new("2034-06-10", PlayerMovementKind::PermanentTransfer)
            },
        ];
        assert_eq!(
            departure(&history, 1, "alpha", |_| Some(400), 500),
            Exit::Down
        );
    }

    fn expiry() -> PlayerMovementEntry {
        PlayerMovementEntry {
            from_team_id: Some("alpha".into()),
            release_reason: Some(ReleaseReason::Expired),
            ..PlayerMovementEntry::new("2034-06-01", PlayerMovementKind::Released)
        }
    }

    /// Given an expired deal, when the player then signs elsewhere,
    /// then the old club lost him at expiry.
    #[test]
    fn a_free_signing_after_expiry_is_no_sale() {
        let history = [
            expiry(),
            PlayerMovementEntry::new("2034-06-10", PlayerMovementKind::FreeAgentSigning),
        ];
        assert_eq!(
            departure(&history, 0, "alpha", |_| None, 500),
            Exit::Expired
        );
    }

    /// Given two home wins, one draw and an away win, when points are totalled,
    /// then each win earns three and draws leave the edge unchanged.
    #[test]
    fn home_advantage_counts_results_instead_of_goal_margin() {
        let mut scores = Scores::default();
        scores.add(4, 0);
        scores.add(1, 1);
        scores.add(0, 1);
        scores.add(2, 0);
        assert_eq!(
            (scores.games, scores.home, scores.edge, scores.goals),
            (4, 2, 3, 9)
        );
    }

    /// Given an academy player already at the club, when he joins the senior squad,
    /// then his new place counts as promotion.
    #[test]
    fn only_a_youth_becoming_a_senior_is_promoted() {
        assert!(promoted(&SquadRole::Youth, &SquadRole::Senior));
        assert!(!promoted(&SquadRole::Senior, &SquadRole::Senior));
    }

    /// Given the same squad and formation, when a new manager takes charge,
    /// then the change is recorded even though Club OVR is unchanged.
    #[test]
    fn a_new_manager_can_inherit_the_same_formation() {
        let mut game = WorldSpec::gate(1).build().expect("world");
        let club = game.teams[0].id.clone();
        let before = Squad::capture(&game, &club);
        game.teams[0].manager_id = Some("new".into());
        let summer = before.compare(&game);
        assert!(summer.changed);
        assert_eq!(summer.manager, 0.0);
        assert_eq!(summer.total(), 0.0);
    }

    /// Given a first choice player whose departure weakens his club, when his contract ends,
    /// then the whole loss goes to expiry and the opening squad is left alone.
    #[test]
    fn the_cost_of_losing_a_starter_at_expiry_is_measured_on_the_remaining_eleven() {
        let mut game = WorldSpec::gate(1).build().expect("world");
        let club = game.teams[0].id.clone();
        let before = Squad::capture(&game, &club);
        let mut loss = 0.0;
        for index in 0..game.players.len() {
            if game.players[index].team_id.as_ref() != Some(&club) {
                continue;
            }
            game.players[index].team_id = None;
            loss = before.closing - rating(&game, &club);
            if loss > 0.01 {
                game.players[index]
                    .record_movement(PlayerMovementEntry {
                        from_team_id: Some(club.clone()),
                        ..expiry()
                    })
                    .expect("release");
                break;
            }
            game.players[index].team_id = Some(club.clone());
        }
        assert!(loss > 0.01);
        let summer = before.compare(&game);
        assert!((summer.expired + loss).abs() < 1e-8);
        assert_eq!(summer.moves, 0.0);
        assert_eq!(summer.other_skills, 0.0);
    }
}
