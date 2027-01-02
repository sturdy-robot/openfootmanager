//! Scratch measurement (jobs wboard-2-q2-30dec, wboard-3-q1-30dec): how often boards sack.
use std::collections::{HashMap, HashSet};

use domain::board::{MandateKind, Stint};
use domain::league::CompetitionType;
use domain::player::SquadRole;
use ofm_core::career::{CareerScope, begin_career};
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::firing::on_course_for_the_mandate;
use ofm_core::game::Game;
use season_harness::played::editions;
use season_harness::driver::{HarnessError, RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::{Scope, WorldSpec};

const SEASONS: u32 = 5;
const FIRST_YEAR: u32 = 2033;

fn env_list(name: &str, default: &str) -> Vec<u64> {
    let text = std::env::var(name).unwrap_or_else(|_| default.into());
    let (a, b) = text.split_once('-').expect("a-b");
    (a.parse().unwrap()..=b.parse().unwrap()).collect()
}

fn lambda() -> String {
    std::env::var("OFM_LAMBDA").unwrap_or_else(|_| "0.3".into())
}

/// The club's English or Portuguese league, if it is one.
fn ours(game: &Game, competition_id: &str) -> bool {
    game.competitions.iter().any(|league| {
        league.id == competition_id
            && league.kind == CompetitionType::League
            && matches!(league.country_id.as_deref(), Some("ENG") | Some("PT"))
    })
}

fn seniors(game: &Game, club: &str) -> usize {
    game.players
        .iter()
        .filter(|p| p.team_id.as_deref() == Some(club) && p.squad_role == SquadRole::Senior)
        .count()
}

#[derive(Clone)]
struct Edition {
    comp: String,
    season: u32,
    rank: u32,
    clubs: u32,
}

struct Computer {
    seed: u64,
    user_club: String,
    editions: HashMap<String, Vec<Edition>>,
    seen_editions: HashSet<(String, u32, String)>,
    seen_ended: HashSet<u64>,
    sat: HashMap<String, u8>,
    max_balance: HashMap<String, i64>,
    closed: HashSet<(String, u32)>,
    mandates: HashMap<(String, String, u32, Option<u64>), domain::board::SeasonMandate>,
}

impl Computer {
    /// Print only: the club's points against its board's request in the edition last played under
    /// this stint, up to the sacking.
    fn against_request(&self, game: &Game, stint: &Stint, date: &str) {
        let mut best: Option<(String, String)> = None;
        for m in self.mandates.values() {
            if m.club_id != stint.club_id || m.stint_id.is_some_and(|id| id != stint.id) {
                continue;
            }
            let Some(edition) = editions(game).into_iter().find(|e| e.id == m.competition_id && e.season == m.season)
            else {
                continue;
            };
            let (mut played, mut points, mut last) = (0, 0, String::new());
            for f in edition.fixtures.iter().filter(|f| f.counts_for_league_standings()) {
                let Some(r) = &f.result else { continue };
                if f.date.as_str() < stint.started_on.as_str() || f.date.as_str() > date {
                    continue;
                }
                let (scored, conceded) = if f.home_team_id == stint.club_id {
                    (r.home_goals, r.away_goals)
                } else if f.away_team_id == stint.club_id {
                    (r.away_goals, r.home_goals)
                } else {
                    continue;
                };
                played += 1;
                points += domain::league::league_points(scored, conceded);
                last = last.max(f.date.clone());
            }
            if played == 0 {
                continue;
            }
            let line = format!(
                "SACKX seed {} stint {} comp {} season {} kind {:?} games {} played {} points {} requested {:.3} target {} floor {} last {}",
                self.seed,
                stint.id,
                m.competition_id,
                m.season as i64 - i64::from(FIRST_YEAR) + 1,
                m.kind,
                m.games,
                played,
                points,
                m.requested_points,
                m.position_target.map_or("-".into(), |v| v.to_string()),
                m.points_floor,
                last,
            );
            if best.as_ref().is_none_or(|b| (&last, &line) > (&b.0, &b.1)) {
                best = Some((last, line));
            }
        }
        match best {
            Some((_, line)) => println!("{line}"),
            None => println!("SACKX seed {} stint {} none", self.seed, stint.id),
        }
    }

    fn read(&mut self, game: &Game) {
        for m in &game.board.mandates {
            self.mandates.insert(
                (m.club_id.clone(), m.competition_id.clone(), m.season, m.stint_id),
                m.clone(),
            );
        }
        for f in &game.board.forecasts {
            if !ours(game, &f.competition_id) {
                continue;
            }
            if self
                .seen_editions
                .insert((f.competition_id.clone(), f.season, f.club_id.clone()))
            {
                let clubs = game
                    .board
                    .forecasts
                    .iter()
                    .filter(|o| o.competition_id == f.competition_id && o.season == f.season)
                    .count() as u32;
                self.editions.entry(f.club_id.clone()).or_default().push(Edition {
                    comp: f.competition_id.clone(),
                    season: f.season,
                    rank: f.ovr_rank,
                    clubs,
                });
            }
        }
        // Each club's highest balance since its last league closed.
        for team in &game.teams {
            if self.editions.contains_key(&team.id) {
                let max = self.max_balance.entry(team.id.clone()).or_insert(team.finance);
                *max = (*max).max(team.finance);
            }
        }
        for e in game.edition_archive.iter() {
            if !ours(game, &e.competition_id)
                || !self.closed.insert((e.competition_id.clone(), e.season))
            {
                continue;
            }
            let mut clubs: Vec<&String> = self
                .editions
                .iter()
                .filter(|(_, list)| list.iter().any(|x| x.comp == e.competition_id && x.season == e.season))
                .map(|(club, _)| club)
                .collect();
            clubs.sort();
            for club in clubs {
                println!(
                    "CLOSE seed {} comp {} season {} club {} date {} maxbalance {}",
                    self.seed,
                    e.competition_id,
                    e.season as i64 - i64::from(FIRST_YEAR) + 1,
                    club,
                    game.clock.today().to_iso(),
                    self.max_balance.remove(club).map_or("-".into(), |v| v.to_string()),
                );
            }
        }
        for stint in &game.board.stints {
            let Some(date) = stint.ended_on.clone() else { continue };
            if !self.seen_ended.insert(stint.id) {
                continue;
            }
            let id = format!("managerial_change_{}_{}", stint.club_id, date);
            if !game.news.iter().any(|n| n.id == id) || stint.club_id == self.user_club {
                continue;
            }
            println!("FIRED seed {} stint {} club {} date {}", self.seed, stint.id, stint.club_id, date);
            self.against_request(game, stint, &date);
            let Some(edition) = self.editions.get(&stint.club_id).and_then(|e| e.last()) else {
                continue;
            };
            let interim = game
                .managers
                .iter()
                .chain(game.retired_managers.iter())
                .find(|m| m.id == stint.manager_id)
                .is_some_and(|m| m.interim);
            let p = &stint.pressure;
            println!(
                "SACK lambda {} seed {} comp {} season {} date {} club {} rank {} clubs {} results {} finance {} review {} drift {} judged {} oncourse {} interim {} satbefore {}",
                lambda(),
                self.seed,
                edition.comp,
                edition.season - FIRST_YEAR + 1,
                date,
                stint.club_id,
                edition.rank,
                edition.clubs,
                p.results,
                p.finance,
                p.review,
                p.drift,
                stint.league_matches_judged.map_or("-".into(), |v| v.to_string()),
                on_course_for_the_mandate(game, stint),
                interim,
                self.sat.get(&stint.manager_id).map_or("-".into(), |v| v.to_string()),
            );
        }
        self.sat = game
            .managers
            .iter()
            .map(|m| (m.id.clone(), m.satisfaction))
            .collect();
    }
}

impl SeasonObserver for Computer {
    fn on_day_end(&mut self, game: &Game, _season: u32, _day: u32) {
        self.read(game);
    }
    fn on_before_rollover(&mut self, game: &Game, _season: u32) {
        self.read(game);
    }
    fn on_season_end(&mut self, game: &Game, _summary: &EndOfSeasonSummary, _season: u32) {
        self.read(game);
    }
}

#[test]
#[ignore = "measurement"]
fn measure_computer() {
    for seed in env_list("SACK_SEEDS", "21-21") {
        let mut game = WorldSpec::gate(seed)
            .with_scope(Scope::Everything)
            .build()
            .expect("the world builds");
        let user_club = game.manager.team_id.clone().expect("a club");
        let mut watch = Computer {
            seed,
            user_club: user_club.clone(),
            editions: HashMap::new(),
            seen_editions: HashSet::new(),
            seen_ended: HashSet::new(),
            sat: HashMap::new(),
            max_balance: HashMap::new(),
            closed: HashSet::new(),
            mandates: HashMap::new(),
        };
        watch.read(&game);
        run_seasons(&mut game, RunOptions::seasons(SEASONS), &mut watch).expect("the run");
        let done: HashSet<(String, u32)> = game
            .edition_archive
            .iter()
            .map(|e| (e.competition_id.clone(), e.season))
            .collect();
        let mut clubs: Vec<_> = watch.editions.iter().collect();
        clubs.sort_by(|a, b| a.0.cmp(b.0));
        for (club, editions) in clubs {
            for e in editions {
                println!(
                    "CLUB lambda {} seed {} comp {} season {} club {} rank {} clubs {} complete {} user {}",
                    lambda(),
                    seed,
                    e.comp,
                    e.season - FIRST_YEAR + 1,
                    club,
                    e.rank,
                    e.clubs,
                    done.contains(&(e.comp.clone(), e.season)),
                    *club == user_club,
                );
            }
        }
    }
}

struct Row {
    comp: String,
    season: u32,
    target: Option<u32>,
    floor: u32,
    requested: f64,
    games: u32,
    rank: u32,
    clubs: u32,
    first_match: String,
    seniors: Option<usize>,
    closed: Option<(u8, String)>,
}

struct User {
    club: String,
    rows: Vec<Row>,
}

impl User {
    fn read(&mut self, game: &Game) {
        let today = game.clock.today().to_iso();
        for m in &game.board.mandates {
            if m.club_id != self.club
                || m.kind != MandateKind::FullEdition
                || !ours(game, &m.competition_id)
                || self.rows.iter().any(|r| r.comp == m.competition_id && r.season == m.season)
            {
                continue;
            }
            let league = game.competitions.iter().find(|l| l.id == m.competition_id).unwrap();
            if league.season != m.season {
                continue;
            }
            let first_match = league
                .fixtures
                .iter()
                .filter(|f| f.counts_for_league_standings())
                .filter(|f| f.home_team_id == self.club || f.away_team_id == self.club)
                .map(|f| f.date.clone())
                .min()
                .unwrap_or_default();
            let f = game.board.forecasts.iter().find(|f| {
                f.club_id == self.club && f.competition_id == m.competition_id && f.season == m.season
            });
            self.rows.push(Row {
                comp: m.competition_id.clone(),
                season: m.season,
                target: m.position_target,
                floor: m.points_floor,
                requested: m.requested_points,
                games: m.games,
                rank: f.map_or(0, |f| f.ovr_rank),
                clubs: league.participant_ids.len() as u32,
                first_match,
                seniors: None,
                closed: None,
            });
        }
        for row in &mut self.rows {
            if row.seniors.is_none() && today >= row.first_match {
                row.seniors = Some(seniors(game, &self.club));
            }
            if row.closed.is_none()
                && game.edition_archive.iter().any(|e| e.is_edition_of(&row.comp, row.season))
            {
                row.closed = Some((game.manager.satisfaction, today.clone()));
            }
        }
    }
}

impl SeasonObserver for User {
    fn on_day_end(&mut self, game: &Game, _season: u32, _day: u32) {
        self.read(game);
    }
    fn on_before_rollover(&mut self, game: &Game, _season: u32) {
        self.read(game);
    }
    fn on_season_end(&mut self, game: &Game, _summary: &EndOfSeasonSummary, _season: u32) {
        self.read(game);
    }
}

fn users_stint(game: &Game) -> Stint {
    let id = game.manager.id.clone();
    game.board
        .stints
        .iter()
        .rfind(|s| s.manager_id == id)
        .cloned()
        .expect("a stint")
}

#[test]
#[ignore = "measurement"]
fn measure_user() {
    let only: Option<usize> = std::env::var("SACK_CAREERS").ok().map(|v| v.parse().unwrap());
    for seed in env_list("SACK_SEEDS", "21-21") {
        let spec = WorldSpec::gate(seed).with_scope(Scope::Everything);
        let world = spec.build().expect("world");
        let mut divisions: Vec<_> = world
            .competitions
            .iter()
            .filter(|l| {
                l.kind == CompetitionType::League
                    && matches!(l.country_id.as_deref(), Some("ENG") | Some("PT"))
            })
            .collect();
        divisions.sort_by(|a, b| a.id.cmp(&b.id));
        let mut careers = Vec::new();
        for d in &divisions {
            let mut ranked: Vec<(u32, String)> = d
                .participant_ids
                .iter()
                .map(|c| {
                    let f = world.board.forecasts.iter().find(|f| {
                        f.club_id == *c && f.competition_id == d.id && f.season == d.season
                    });
                    (f.expect("a forecast").ovr_rank, c.clone())
                })
                .collect();
            ranked.sort();
            let n = ranked.len();
            for decile in 0..10 {
                // Alternate between the two clubs of a decile from seed to seed.
                let first = decile * n / 10;
                let size = (decile + 1) * n / 10 - first;
                let index = first + (seed as usize) % size;
                careers.push((d.id.clone(), decile + 1, ranked[index].1.clone()));
            }
        }
        println!("DIVISIONS seed {seed} {:?}", divisions.iter().map(|d| (&d.id, d.participant_ids.len())).collect::<Vec<_>>());
        for (division, decile, club) in careers.into_iter().take(only.unwrap_or(usize::MAX)) {
            let (mut game, stats) = spec.build_before_the_career().expect("world");
            begin_career(&mut game, &club, CareerScope::default(), stats).expect("career");
            game.followed_region_ids.clear();
            game.followed_competition_ids.clear();
            let tag = format!("lambda {} seed {seed} division {division} decile {decile} club {club}", lambda());
            println!("CAREER_START {tag} sat {}", game.manager.satisfaction);
            let mut watch = User { club: club.clone(), rows: Vec::new() };
            watch.read(&game);
            let options = RunOptions {
                keep_manager_employed: false,
                ..RunOptions::seasons(SEASONS)
            };
            let result = run_seasons(&mut game, options, &mut watch);
            let sacked = match result {
                Ok(_) => None,
                Err(HarnessError::ManagerLost { .. }) => {
                    watch.read(&game);
                    let stint = users_stint(&game);
                    let date = stint.ended_on.clone().expect("ended");
                    let message = format!("board_fired_{club}_{date}");
                    assert!(game.messages.iter().any(|m| m.id == message), "not a sacking: {tag}");
                    let oncourse = on_course_for_the_mandate(&game, &stint);
                    // The edition he was sacked in: the last whose first match was due.
                    let row = watch
                        .rows
                        .iter()
                        .rposition(|r| r.closed.as_ref().is_none_or(|c| c.1 >= date));
                    let open = row.map(|i| (watch.rows[i].comp.clone(), watch.rows[i].season));
                    let p = stint.pressure;
                    println!(
                        "SACKED {tag} date {date} comp {} season {} results {} finance {} review {} drift {} oncourse {oncourse} judged {}",
                        open.as_ref().map_or("-", |o| o.0.as_str()),
                        open.as_ref().map_or("-".into(), |o| (o.1 - FIRST_YEAR + 1).to_string()),
                        p.results, p.finance, p.review, p.drift,
                        stint.league_matches_judged.map_or("-".into(), |v| v.to_string()),
                    );
                    // Play the world on so that season's table is final.
                    if let Some((comp, season)) = &open {
                        for _ in 0..450 {
                            if game.edition_archive.iter().any(|e| e.is_edition_of(comp, *season)) {
                                break;
                            }
                            if ofm_core::end_of_season::is_season_complete(&game) {
                                ofm_core::end_of_season::advance_to_next_season(&mut game).expect("rollover");
                            } else {
                                ofm_core::turn::process_day(&mut game);
                            }
                        }
                    }
                    Some(date)
                }
                Err(other) => panic!("{tag}: {other}"),
            };
            let stint = users_stint(&game);
            for row in &watch.rows {
                let table = game.edition_archive.iter().find(|e| e.is_edition_of(&row.comp, row.season));
                let place = table.and_then(|e| e.standings.iter().position(|s| s.team_id == club));
                let points = table.zip(place).map(|(e, i)| e.standings[i].points);
                let place = place.map(|i| i as u32 + 1);
                let met = place.zip(points).map(|(at, pts)| row.target.is_some_and(|t| at <= t) || pts >= row.floor);
                let review = stint.reviews.iter().find(|r| r.competition_id == row.comp && r.season == row.season);
                let dash = |v: Option<String>| v.unwrap_or_else(|| "-".into());
                // Only what happened while he was in charge.
                let closed = row.closed.as_ref().filter(|c| sacked.as_ref().is_none_or(|d| c.1 <= *d));
                println!(
                    "USEASON {tag} comp {} season {} rank {} clubs {} target {} floor {} requested {:.3} games {} seniors {} first_match {} place {} points {} met {} closed_on {} satend {} review {}",
                    row.comp,
                    row.season - FIRST_YEAR + 1,
                    row.rank,
                    row.clubs,
                    dash(row.target.map(|v| v.to_string())),
                    row.floor,
                    row.requested,
                    row.games,
                    dash(row.seniors.map(|v| v.to_string())),
                    row.first_match,
                    dash(place.map(|v| v.to_string())),
                    dash(points.map(|v| v.to_string())),
                    dash(met.map(|v| v.to_string())),
                    dash(closed.map(|c| c.1.clone())),
                    dash(closed.map(|c| c.0.to_string())),
                    dash(review.map(|r| format!("{:?}", r.verdict))),
                );
            }
            println!("CAREER_END {tag} sacked {}", sacked.unwrap_or_else(|| "no".into()));
        }
    }
}
