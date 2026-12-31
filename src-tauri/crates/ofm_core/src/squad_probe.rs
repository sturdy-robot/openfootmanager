//! Measurement only, never merged: what clubs decide about players, as they decide it.
//!
//! Off until [`start`]. The game's code tells it what is about to happen or has just happened; it
//! reads the game, writes what it saw to a list of its own, and gives nothing back. It changes no
//! field of the game and draws no random number, so a run with it is the run without it (the
//! measurement proves that with the world's fingerprint).

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use chrono::NaiveDate;
use domain::player::{Player, Position, SquadRole};
use domain::team::Team;
use serde::Serialize;

use crate::contract_wage_policy::{ClubWageFacts, WagePolicyVerdict};
use crate::game::Game;
use crate::player_tier::A_TIER_MIN_RATING;
use crate::squad_floor::{BroughtIn, free_agents_best_first, group_index};

#[derive(Default)]
struct Notes {
    events: Vec<Event>,
    /// Where the game is, for the gaps it finds: `weekly`, `rollover` or `floor`, and for whom.
    place: &'static str,
    need: &'static str,
    /// The last word on each player whose contract is running down.
    reviews: HashMap<String, Review>,
    /// A club that finds nobody asks again every week: one event the first time, a count after.
    failures: HashMap<(String, usize), (Unfilled, usize)>,
}

static NOTES: Mutex<Option<Notes>> = Mutex::new(None);

fn notes() -> MutexGuard<'static, Option<Notes>> {
    NOTES.lock().expect("nothing panics while taking notes")
}

pub fn start() {
    *notes() = Some(Notes::default());
}

fn on() -> bool {
    notes().is_some()
}

fn note(event: Event) {
    if let Some(notes) = notes().as_mut() {
        notes.events.push(event);
    }
}

/// What has been seen since the last call.
pub fn take() -> Vec<Event> {
    notes()
        .as_mut()
        .map(|notes| std::mem::take(&mut notes.events))
        .unwrap_or_default()
}

/// How often each club asked again in vain, `(club, group, times)`, and starts the counts afresh.
pub fn take_repeats() -> Vec<(String, usize, usize)> {
    let mut repeats: Vec<_> = notes()
        .as_mut()
        .map(|notes| std::mem::take(&mut notes.failures))
        .unwrap_or_default()
        .into_iter()
        .map(|((club, group), (_, times))| (club, group, times))
        .collect();
    repeats.sort();
    repeats
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "t")]
pub enum Event {
    Gap(Box<Gap>),
    Graduated(Box<Gap>),
    Released(Released),
    Renewed(Renewed),
    Retired(Retired),
    Picked(Picked),
    Settled(Settled),
}

/// A player as he stands.
#[derive(Debug, Clone, Serialize)]
pub struct Person {
    pub pid: String,
    pub ovr: u8,
    pub pot: u8,
    pub age: i32,
}

/// A free agent as one club sees him.
#[derive(Debug, Clone, Serialize)]
pub struct Agent {
    #[serde(flatten)]
    pub who: Person,
    pub ask: u32,
    /// `ok`, `waived` (over the wage limit, allowed for the squad floor) or `refused`.
    pub wage_rule: &'static str,
    pub injured: bool,
}

/// A place in a club's senior squad: who took it, and who else could have.
#[derive(Debug, Clone, Serialize)]
pub struct Gap {
    pub date: String,
    pub club: String,
    pub place: &'static str,
    pub need: &'static str,
    pub grp: usize,
    /// Seniors per group before it is filled, GK DEF MID FWD.
    pub seniors: [usize; 4],
    /// `promoted`, `signed`, `nobody`, or `graduated` for a youngster past the academy's age.
    pub how: &'static str,
    pub got: Option<Person>,
    /// What a player signed for it is paid.
    pub pays: Option<u32>,
    /// The club's best youngster for the place.
    pub youngster: Option<Person>,
    pub free: usize,
    pub refused: usize,
    /// The first a club would ask: fit before injured, then by rating.
    pub best: Option<Agent>,
    /// The first of them the wage rule allows.
    pub affordable: Option<Agent>,
    /// Free agents rated above the youngster, and those of them the wage rule allows.
    pub better: usize,
    pub better_affordable: usize,
    /// Of the free agents with A-tier potential or better, how many, and how many it allows.
    pub talents: usize,
    pub talents_affordable: usize,
    pub bill: i64,
    pub budget: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The club does not want him for another contract.
    NotWanted,
    /// Wanted, and the wage rule refuses what he asks.
    WageRefused,
    /// Wanted and affordable, and he says no.
    HeRefused,
    /// Wanted, and no contract length works.
    NoTerms,
}

/// The club's last decision on a contract running down, and how many reviews said each thing.
#[derive(Debug, Clone, Serialize)]
pub struct Review {
    pub last: Verdict,
    pub date: String,
    pub not_wanted: u32,
    pub wage_refused: u32,
    pub other: u32,
    pub ask: u32,
    pub wage: u32,
    pub bill: i64,
    pub budget: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Released {
    pub date: String,
    #[serde(flatten)]
    pub who: Person,
    pub club: String,
    pub grp: usize,
    pub youth: bool,
    pub on_loan: bool,
    pub wage: u32,
    /// `expired` or `terminated`.
    pub reason: &'static str,
    /// None when no AI club ever reviewed him: the player's own club, or a contract cut short.
    pub review: Option<Review>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Renewed {
    pub date: String,
    #[serde(flatten)]
    pub who: Person,
    pub club: String,
    pub grp: usize,
    pub youth: bool,
    pub wage: u32,
    pub ask: u32,
    pub years: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Retired {
    pub date: String,
    #[serde(flatten)]
    pub who: Person,
    pub club: Option<String>,
    pub grp: usize,
    /// `age`, or the trial rule he goes by.
    pub why: &'static str,
}

/// Another club's youngster is about to be taken in his last academy season.
#[derive(Debug, Clone, Serialize)]
pub struct Picked {
    pub date: String,
    #[serde(flatten)]
    pub who: Person,
    pub club: String,
    pub grp: usize,
    pub place: &'static str,
}

/// A player his club could not pay in full, about to stay for less.
#[derive(Debug, Clone, Serialize)]
pub struct Settled {
    pub date: String,
    #[serde(flatten)]
    pub who: Person,
    pub club: String,
    pub grp: usize,
    pub youth: bool,
    pub wage: u32,
    pub ask: u32,
    pub gets: u32,
    pub years: u32,
    pub bill: i64,
    pub budget: i64,
}

fn today(game: &Game) -> NaiveDate {
    game.clock.current_date.date_naive()
}

fn person(player: &Player, today: NaiveDate) -> Person {
    Person {
        pid: player.id.clone(),
        ovr: player.ovr,
        pot: player.potential,
        age: domain::age::age_on_or_unknown(today, &player.date_of_birth),
    }
}

/// Where the game is when it finds the gaps that follow.
pub(crate) fn place(place: &'static str, need: &'static str) {
    if let Some(notes) = notes().as_mut() {
        notes.place = place;
        notes.need = need;
    }
}

/// Only what the gap is for, the place staying what it was.
pub(crate) fn need(need: &'static str) {
    if let Some(notes) = notes().as_mut() {
        notes.need = need;
    }
}

fn look(game: &Game, team: &Team, group: &Position, youngster: Option<&Player>) -> Gap {
    let today = today(game);
    let facts = ClubWageFacts::of(game, &team.id);
    let agents = free_agents_best_first(game, group);
    let mut gap = Gap {
        date: today.to_string(),
        club: team.id.clone(),
        place: "",
        need: "",
        grp: group_index(group),
        seniors: crate::squad_floor::senior_counts(game, &team.id),
        how: "",
        got: None,
        pays: None,
        youngster: youngster.map(|player| person(player, today)),
        free: agents.len(),
        refused: 0,
        best: None,
        affordable: None,
        better: 0,
        better_affordable: 0,
        talents: 0,
        talents_affordable: 0,
        bill: crate::finances::calc_wages(game, &team.id),
        budget: team.wage_budget,
    };
    for index in agents {
        let player = &game.players[index];
        let joins_for = crate::trial_rules::wage_to_join(&facts, team, player, today);
        let ask = joins_for.unwrap_or_else(|| crate::contracts::expected_wage(player, team, today));
        let verdict = facts.verdict(team, player, ask);
        let allowed = joins_for.is_some() && verdict.permits();
        gap.refused += usize::from(!allowed);
        let better = youngster.is_some_and(|youngster| player.ovr > youngster.ovr);
        gap.better += usize::from(better);
        gap.better_affordable += usize::from(better && allowed);
        let talent = player.potential >= A_TIER_MIN_RATING;
        gap.talents += usize::from(talent);
        gap.talents_affordable += usize::from(talent && allowed);
        if gap.best.is_some() && (gap.affordable.is_some() || !allowed) {
            continue;
        }
        let agent = Agent {
            who: person(player, today),
            ask,
            wage_rule: match verdict {
                _ if joins_for.is_none() => "budget",
                WagePolicyVerdict::WithinPolicy => "ok",
                WagePolicyVerdict::OverPolicyToKeepSquadFloor => "waived",
                WagePolicyVerdict::OverPolicy => "refused",
            },
            injured: player.injury.is_some(),
        };
        if gap.best.is_none() {
            gap.best = Some(agent.clone());
        }
        if allowed && gap.affordable.is_none() {
            gap.affordable = Some(agent);
        }
    }
    gap
}

/// The gap a club is about to fill, before anyone moves.
pub(crate) fn before_filling(game: &Game, team: &Team, group: &Position) -> Option<Gap> {
    if !on() {
        return None;
    }
    let youngster = crate::trial_rules::promotable_youngster(game, &team.id, group)
        .map(|index| &game.players[index]);
    Some(look(game, team, group, youngster))
}

/// What two failures of one club in one group have in common when they are the same failure.
#[derive(PartialEq, Eq)]
struct Unfilled {
    place: &'static str,
    best: Option<String>,
}

/// The same gap once someone has filled it, or nobody has.
pub(crate) fn after_filling(game: &Game, gap: Option<Gap>, brought: &Option<BroughtIn>) {
    let Some(mut gap) = gap else {
        return;
    };
    let id = match brought {
        Some(BroughtIn::Promoted(id)) => {
            gap.how = "promoted";
            Some(id)
        }
        Some(BroughtIn::Signed(id)) => {
            gap.how = "signed";
            Some(id)
        }
        None => {
            gap.how = "nobody";
            None
        }
    };
    let came = id.and_then(|id| game.players.iter().find(|player| &player.id == id));
    gap.got = came.map(|player| person(player, today(game)));
    gap.pays = came.filter(|_| gap.how == "signed").map(Player::wage);
    let mut notes = notes();
    let Some(notes) = notes.as_mut() else {
        return;
    };
    gap.place = notes.place;
    gap.need = notes.need;
    let key = (gap.club.clone(), gap.grp);
    if gap.got.is_some() {
        notes.events.push(Event::Gap(Box::new(gap)));
        return;
    }
    let failure = Unfilled {
        place: gap.place,
        best: gap.best.as_ref().map(|agent| agent.who.pid.clone()),
    };
    match notes.failures.get_mut(&key) {
        Some((last, times)) => {
            *times += 1;
            if *last != failure {
                *last = failure;
                notes.events.push(Event::Gap(Box::new(gap)));
            }
        }
        None => {
            notes.failures.insert(key, (failure, 1));
            notes.events.push(Event::Gap(Box::new(gap)));
        }
    }
}

/// A youngster past the academy's age has just become a senior.
pub(crate) fn graduated(game: &Game, position: usize) {
    if !on() {
        return;
    }
    let player = &game.players[position];
    let Some(team) = game
        .teams
        .iter()
        .find(|team| Some(team.id.as_str()) == player.team_id.as_deref())
    else {
        return;
    };
    let mut gap = look(
        game,
        team,
        &player.position.to_group_position(),
        Some(player),
    );
    gap.how = "graduated";
    gap.got = gap.youngster.clone();
    note(Event::Graduated(Box::new(gap)));
}

/// The club has decided on a contract that is running down, and not renewed it.
pub(crate) fn not_renewed(game: &Game, team: &Team, player: &Player, verdict: Verdict) {
    if !on() {
        return;
    }
    let today = today(game);
    let ask = crate::contracts::renewal_ask(player, team, today);
    // The bill is only worth a pass over the world when it is the reason.
    let bill = if verdict == Verdict::WageRefused {
        crate::finances::calc_wages(game, &team.id)
    } else {
        0
    };
    let mut notes = notes();
    let Some(notes) = notes.as_mut() else {
        return;
    };
    let review = notes
        .reviews
        .entry(player.id.clone())
        .or_insert_with(|| Review {
            last: verdict,
            date: String::new(),
            not_wanted: 0,
            wage_refused: 0,
            other: 0,
            ask,
            wage: 0,
            bill: 0,
            budget: 0,
        });
    review.last = verdict;
    review.date = today.to_string();
    review.ask = ask;
    review.wage = player.wage();
    review.bill = bill;
    review.budget = team.wage_budget;
    match verdict {
        Verdict::NotWanted => review.not_wanted += 1,
        Verdict::WageRefused => review.wage_refused += 1,
        _ => review.other += 1,
    }
}

/// The club has agreed a new contract, not yet written: he is still on the old one.
pub(crate) fn renewing(game: &Game, team: &Team, player: &Player, ask: u32, years: u32) {
    if !on() {
        return;
    }
    let today = today(game);
    if let Some(notes) = notes().as_mut() {
        notes.reviews.remove(&player.id);
        notes.events.push(Event::Renewed(Renewed {
            date: today.to_string(),
            who: person(player, today),
            club: team.id.clone(),
            grp: group_index(&player.position),
            youth: player.squad_role == SquadRole::Youth,
            wage: player.wage(),
            ask,
            years,
        }));
    }
}

/// A contract is about to end.
pub(crate) fn releasing(game: &Game, player: &Player, club: &str, reason: &'static str) {
    if !on() {
        return;
    }
    let today = today(game);
    if let Some(notes) = notes().as_mut() {
        let review = notes.reviews.remove(&player.id);
        notes.events.push(Event::Released(Released {
            date: today.to_string(),
            who: person(player, today),
            club: club.to_string(),
            grp: group_index(&player.position),
            youth: player.squad_role == SquadRole::Youth,
            on_loan: player.active_loan.is_some(),
            wage: player.wage(),
            reason,
            review,
        }));
    }
}

/// A player is about to retire.
pub(crate) fn retiring(player: &Player, today: NaiveDate, why: &'static str) {
    if !on() {
        return;
    }
    note(Event::Retired(Retired {
        date: today.to_string(),
        who: person(player, today),
        club: player.contract_club_id().map(str::to_string),
        grp: group_index(&player.position),
        why,
    }));
}

/// `to` is about to take this youngster from his club.
pub(crate) fn picked(game: &Game, index: usize, to: &Team) {
    let today = today(game);
    let player = &game.players[index];
    if let Some(notes) = notes().as_mut() {
        let place = notes.place;
        notes.events.push(Event::Picked(Picked {
            date: today.to_string(),
            who: person(player, today),
            club: to.id.clone(),
            grp: group_index(&player.position),
            place,
        }));
    }
}

/// The club is about to renew him for `gets`, less than the `ask` its board refused.
pub(crate) fn settling(game: &Game, team: &Team, player: &Player, ask: u32, gets: u32, years: u32) {
    if !on() {
        return;
    }
    let today = today(game);
    note(Event::Settled(Settled {
        date: today.to_string(),
        who: person(player, today),
        club: team.id.clone(),
        grp: group_index(&player.position),
        youth: player.squad_role == SquadRole::Youth,
        wage: player.wage(),
        ask,
        gets,
        years,
        bill: crate::finances::calc_wages(game, &team.id),
        budget: team.wage_budget,
    }));
}

/// A free agent rated A or better, or with the potential, against every AI club. The three numbers
/// of an array are the clubs of the lowest, middle and highest third by reputation.
#[derive(Debug, Clone, Serialize)]
pub struct Prospects {
    #[serde(flatten)]
    pub who: Person,
    pub grp: usize,
    /// The most common wage he asks: it differs only for clubs of a very low reputation.
    pub ask: u32,
    /// Clubs whose weakest senior in his group is rated below him.
    pub improves: [usize; 3],
    /// Of those, the clubs the wage rule lets pay what he asks.
    pub improves_can_pay: [usize; 3],
    /// Of those, the clubs that could pay it if the weakest senior came off the bill.
    pub improves_can_swap: [usize; 3],
    /// Of those, the clubs that could pay the least anyone is paid.
    pub improves_can_pay_minimum: [usize; 3],
    /// Clubs that could pay what he asks, whether he improves them or not.
    pub can_pay: [usize; 3],
    /// Over the clubs he improves, the median of: the mean wage of a senior, the wage of the
    /// weakest senior in his group, and what is left under the wage limit (0 when over it).
    pub club_mean_wage: i64,
    pub weakest_wage: i64,
    pub room: i64,
}

struct ClubView<'a> {
    team: &'a Team,
    third: usize,
    facts: ClubWageFacts,
    bill: i64,
    limit: i64,
    mean_wage: i64,
    /// Rating and wage of the weakest senior per group.
    weakest: [Option<(u8, u32)>; 4],
}

fn median(mut values: Vec<i64>) -> i64 {
    values.sort_unstable();
    values.get(values.len() / 2).copied().unwrap_or(0)
}

fn views(game: &Game) -> Vec<ClubView<'_>> {
    let user = game.manager.team_id.as_deref();
    let mut teams: Vec<&Team> = game
        .teams
        .iter()
        .filter(|team| Some(team.id.as_str()) != user)
        .collect();
    teams.sort_by(|left, right| {
        left.reputation
            .cmp(&right.reputation)
            .then_with(|| left.id.cmp(&right.id))
    });
    let count = teams.len();
    let mut squads: HashMap<&str, Vec<&Player>> = HashMap::new();
    for player in &game.players {
        if let Some(club) = player.team_id.as_deref()
            && player.squad_role == SquadRole::Senior
        {
            squads.entry(club).or_default().push(player);
        }
    }
    teams
        .into_iter()
        .enumerate()
        .map(|(rank, team)| {
            let squad = squads
                .get(team.id.as_str())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let mut weakest: [Option<(u8, u32)>; 4] = [None; 4];
            for player in squad {
                let place = &mut weakest[group_index(&player.position)];
                if place.is_none_or(|(ovr, _)| player.ovr < ovr) {
                    *place = Some((player.ovr, player.wage()));
                }
            }
            let bill = crate::finances::calc_wages(game, &team.id);
            let wages: i64 = squad.iter().map(|player| i64::from(player.wage())).sum();
            ClubView {
                team,
                third: rank * 3 / count.max(1),
                facts: ClubWageFacts::of(game, &team.id),
                bill,
                // The board's limit: 110% of the budget, or the bill it already has.
                limit: (team.wage_budget * 110 / 100).max(bill),
                mean_wage: wages / (squad.len().max(1) as i64),
                weakest,
            }
        })
        .collect()
}

/// Every free agent rated A or better or with the potential, against every AI club today.
pub fn prospects(game: &Game) -> Vec<Prospects> {
    let today = today(game);
    let clubs = views(game);
    game.players
        .iter()
        .filter(|player| player.team_id.is_none() && !player.retired)
        .filter(|player| player.ovr.max(player.potential) >= A_TIER_MIN_RATING)
        .map(|player| {
            let grp = group_index(&player.position);
            let mut row = Prospects {
                who: person(player, today),
                grp,
                ask: 0,
                improves: [0; 3],
                improves_can_pay: [0; 3],
                improves_can_swap: [0; 3],
                improves_can_pay_minimum: [0; 3],
                can_pay: [0; 3],
                club_mean_wage: 0,
                weakest_wage: 0,
                room: 0,
            };
            let (mut asks, mut means, mut lowest, mut rooms) = (vec![], vec![], vec![], vec![]);
            for club in &clubs {
                let ask = crate::contracts::expected_wage(player, club.team, today);
                asks.push(i64::from(ask));
                let can_pay = club.facts.verdict(club.team, player, ask).permits();
                row.can_pay[club.third] += usize::from(can_pay);
                let Some((ovr, wage)) = club.weakest[grp] else {
                    continue;
                };
                if player.ovr <= ovr {
                    continue;
                }
                let minimum = crate::contracts::MINIMUM_DEFAULT_WAGE as u32;
                row.improves[club.third] += 1;
                row.improves_can_pay[club.third] += usize::from(can_pay);
                row.improves_can_swap[club.third] += usize::from(
                    can_pay || club.bill - i64::from(wage) + i64::from(ask) <= club.limit,
                );
                row.improves_can_pay_minimum[club.third] +=
                    usize::from(club.facts.verdict(club.team, player, minimum).permits());
                means.push(club.mean_wage);
                lowest.push(i64::from(wage));
                rooms.push(club.limit - club.bill);
            }
            row.ask = median(asks) as u32;
            row.club_mean_wage = median(means);
            row.weakest_wage = median(lowest);
            row.room = median(rooms);
            row
        })
        .collect()
}
