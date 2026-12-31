//! Measurement only, never merged: the planned rules for youngsters and free agents (#1694), each
//! behind a switch read from the environment once. All off, the game is the game: no hook below
//! draws a random number, changes an order or writes a field.
//!
//! | Variable | Meaning, unset or 0 being off |
//! |-|-|
//! | `OFM_RULE_LEAVE21=1` | An academy player nobody picked by the first season end he is 21 at moves up only rated 77+ or with the potential, else leaves the game. Recruits join at 14. |
//! | `OFM_RULE_RETIRE2=600` | A free agent under 77 in rating and potential retires at the first season end he has been without a club for this many days. |
//! | `OFM_RULE_RETIRE3=965` | The same number of days for one rated 70 to 76. |
//! | `OFM_RULE_RETIRE2_PER_SEASON=1000` | At most this many of them a season end, longest waiting first. |
//! | `OFM_RULE_NATIONS=18` | None of them retires while his nation would be left with fewer players, counted as the World Cup's top-up counts. |
//! | `OFM_RULE_ASK=365` | A free agent rated 77+ or with the potential asks for less in a straight line, to the 500 minimum after this many days. |
//! | `OFM_RULE_WEEKLY=33` | The clubs in this lowest percent by reputation look for one free agent every week, with real room for his wage. |
//! | `OFM_RULE_WEEKLY_WAIVER=1` | They may use the wage rule's squad-floor exception too. |
//! | `OFM_RULE_WEEKLY_SQUAD=22` | Only while they have fewer seniors than this. |
//! | `OFM_RULE_WEEKLY_WAIT=30` | Only for a free agent who has been without a club for this many days, so for no other club's youngster. |
//! | `OFM_RULE_GAP=1` | A gap goes to the better of the club's best youngster and the best free agent it can pay, the youngster too when only his potential is higher. |
//! | `OFM_RULE_ACCEPT=6` | A player his club wants and the wage rule refuses takes the most the rule allows, 500 or more, at a review with this many days or fewer left. |
//! | `OFM_RULE_ACCEPT_ROOM=1` | Only what keeps the bill within 110% of the budget: a club past it may not go on paying what it pays. |
//! | `OFM_RULE_ACCEPT_KEEP=1` | With the last one: he also stays when his new wage is not above his present one. |
//! | `OFM_RULE_HORIZON=1` | A free agent signed by squad planning gets a deal that ends after the renewal horizon, so that the club counts him. |
//! | `OFM_RULE_THRIFT=365` | A club whose bill is above its budget signs only for the 500 minimum: a free agent who asks no more, or who has been without a club for this many days. When nobody else can come, one it needs for the squad floor still gets what he asks. |
//! | `OFM_RULE_WEEKLY_CASH=1` | No weekly search for a club with less than nothing in the bank. |
//! | `OFM_RULE_LASTYEAR=33` | The clubs in this lowest percent may take another club's youngster in his last academy season, when he is better than their weakest senior in his group and under 77 in rating and potential. |
//! | `OFM_RULE_PROMOTE_AGE=16` | No younger academy player is promoted for a gap, unless the club is under the squad floor there and nobody else can come. |
//! | `OFM_RULE_PROTECT=1` | Players in the world on its first day never go by the first two rules. |

use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex, MutexGuard};

use chrono::{Datelike, Months, NaiveDate};
use domain::player::{Player, PlayerMovementKind, Position, SquadRole};
use domain::team::Team;

use crate::contract_wage_policy::{ClubWageFacts, WagePolicyVerdict};
use crate::contracts::ContractReleaseReason;
use crate::game::Game;
use crate::player_tier::A_TIER_MIN_RATING;
use crate::squad_floor::{
    BroughtIn, MIN_PLAYERS_PER_GROUP, Shortage, best_academy_player, best_academy_player_of,
    free_agents_best_first, senior_counts, squad_shortfall,
};

/// The age a recruit joins an academy at when youngsters leave at 21.
pub(crate) const RECRUIT_AGE: u32 = 14;
/// From this rating a low-tier free agent has `OFM_RULE_RETIRE3` days.
const B_TIER_MIN_RATING: u8 = 70;

#[derive(Debug)]
struct Rules {
    leave21: i64,
    retire2: i64,
    retire3: i64,
    retire2_per_season: i64,
    nations: i64,
    ask: i64,
    weekly: i64,
    weekly_waiver: i64,
    weekly_squad: i64,
    weekly_wait: i64,
    gap: i64,
    accept: i64,
    accept_room: i64,
    accept_keep: i64,
    horizon: i64,
    thrift: i64,
    weekly_cash: i64,
    lastyear: i64,
    promote_age: i64,
    protect: i64,
}

static RULES: LazyLock<Rules> = LazyLock::new(|| {
    let value = |name: &str| {
        std::env::var(format!("OFM_RULE_{name}"))
            .map_or(0, |text| text.parse().expect("a rule's value is a number"))
    };
    Rules {
        leave21: value("LEAVE21"),
        retire2: value("RETIRE2"),
        retire3: value("RETIRE3"),
        retire2_per_season: value("RETIRE2_PER_SEASON"),
        nations: value("NATIONS"),
        ask: value("ASK"),
        weekly: value("WEEKLY"),
        weekly_waiver: value("WEEKLY_WAIVER"),
        weekly_squad: value("WEEKLY_SQUAD"),
        weekly_wait: value("WEEKLY_WAIT"),
        gap: value("GAP"),
        accept: value("ACCEPT"),
        accept_room: value("ACCEPT_ROOM"),
        accept_keep: value("ACCEPT_KEEP"),
        horizon: value("HORIZON"),
        thrift: value("THRIFT"),
        weekly_cash: value("WEEKLY_CASH"),
        lastyear: value("LASTYEAR"),
        promote_age: value("PROMOTE_AGE"),
        protect: value("PROTECT"),
    }
});

/// The rules in force, for a run's log.
pub fn in_force() -> String {
    format!("{:?}", *RULES)
}

pub(crate) fn youngsters_leave_at_21() -> bool {
    RULES.leave21 > 0
}

pub(crate) fn signing_makes_a_senior() -> bool {
    RULES.gap > 0 || RULES.lastyear > 0
}

/// Who has been without a club since when, and who was there on the first day. Looked up by
/// player, never walked, so its order decides nothing.
#[derive(Default)]
struct Memory {
    free_since: HashMap<String, NaiveDate>,
    from_the_start: Option<HashSet<String>>,
}

static MEMORY: LazyLock<Mutex<Memory>> = LazyLock::new(Mutex::default);

fn memory() -> MutexGuard<'static, Memory> {
    MEMORY.lock().expect("nothing panics while remembering")
}

/// Once a day, after the day's releases: who is without a club from today on.
pub(crate) fn note_who_is_free(game: &Game) {
    if RULES.retire2 == 0
        && RULES.ask == 0
        && RULES.protect == 0
        && RULES.weekly_wait == 0
        && RULES.thrift == 0
    {
        return;
    }
    let today = game.clock.current_date.date_naive();
    let mut memory = memory();
    if memory.from_the_start.is_none() {
        memory.from_the_start = Some(game.players.iter().map(|p| p.id.clone()).collect());
    }
    for player in &game.players {
        if player.team_id.is_none() && !player.retired {
            if !memory.free_since.contains_key(&player.id) {
                memory.free_since.insert(player.id.clone(), today);
            }
        } else {
            memory.free_since.remove(&player.id);
        }
    }
}

fn protected(player: &Player) -> bool {
    RULES.protect > 0
        && memory()
            .from_the_start
            .as_ref()
            .is_some_and(|ids| ids.contains(&player.id))
}

fn a_tier(player: &Player) -> bool {
    player.ovr.max(player.potential) >= A_TIER_MIN_RATING
}

/// What a free agent asks once he has waited: `ask` falling in a straight line to nothing, of
/// which `rounded` makes a wage no lower than the minimum.
pub(crate) fn ask_after_waiting(
    player: &Player,
    ask: f32,
    today: NaiveDate,
    rounded: impl Fn(f32) -> u32,
) -> u32 {
    let days = RULES.ask;
    if days == 0 || player.team_id.is_some() || !a_tier(player) {
        return rounded(ask);
    }
    let waited = memory()
        .free_since
        .get(&player.id)
        .map_or(0, |since| (today - *since).num_days());
    rounded(ask * (1.0 - waited as f32 / days as f32).max(0.0))
}

/// Whether the weekly planning leaves this academy player, past its age, for the season end.
pub(crate) fn waits_for_the_season_end(player: &Player) -> bool {
    youngsters_leave_at_21() && !protected(player)
}

fn past_the_academy(player: &Player, on: NaiveDate) -> bool {
    player.squad_role == SquadRole::Youth
        && !player.retired
        && domain::age::age_on_or_unknown(on, &player.date_of_birth)
            >= crate::roster::YOUTH_ACADEMY_MAX_AGE
}

/// Another club bought him while he was in an academy: he has been picked.
fn was_bought(player: &Player) -> bool {
    player
        .movement_history
        .iter()
        .any(|entry| entry.kind == PlayerMovementKind::PermanentTransfer)
}

fn nation_of(player: &Player) -> &str {
    if player.football_nation.is_empty() {
        &player.nationality
    } else {
        &player.football_nation
    }
}

/// The low-tier free agents who have waited long enough to retire, longest waiting first.
fn done_waiting(game: &Game, today: NaiveDate) -> Vec<usize> {
    let memory = memory();
    let mut waited: Vec<(NaiveDate, &str, usize)> = game
        .players
        .iter()
        .enumerate()
        .filter(|(_, player)| {
            player.team_id.is_none()
                && player.contract_club_id().is_none()
                && !player.retired
                && !a_tier(player)
        })
        .filter_map(|(index, player)| {
            let since = *memory.free_since.get(&player.id)?;
            let allowed = if RULES.retire3 > 0 && player.ovr >= B_TIER_MIN_RATING {
                RULES.retire3
            } else {
                RULES.retire2
            };
            ((today - since).num_days() >= allowed).then_some((since, player.id.as_str(), index))
        })
        .collect();
    waited.sort_unstable();
    waited.into_iter().map(|(_, _, index)| index).collect()
}

fn retire_who_waited(game: &mut Game, today: NaiveDate, season: u32) {
    let mut leavers = done_waiting(game, today);
    leavers.retain(|&index| !protected(&game.players[index]));
    if RULES.nations > 0 {
        let mut left_in: HashMap<&str, i64> = HashMap::new();
        for player in &game.players {
            *left_in.entry(nation_of(player)).or_default() += 1;
        }
        leavers.retain(|&index| {
            let left = left_in
                .get_mut(nation_of(&game.players[index]))
                .expect("his nation was counted");
            let can_go = *left > RULES.nations;
            *left -= i64::from(can_go);
            can_go
        });
    }
    if RULES.retire2_per_season > 0 {
        leavers.truncate(RULES.retire2_per_season as usize);
    }
    crate::aging::leave_the_game(game, &leavers, "retire2", today, season);
}

/// At a season end, once the season's growth and retirements are done and before clubs plan: the
/// free agents who have waited too long retire, and the youngsters of 21 who are A tier, or whom
/// another club bought, or who are protected, move up.
pub(crate) fn before_the_clubs_plan(game: &mut Game, today: NaiveDate, season: u32) {
    note_who_is_free(game);
    if RULES.retire2 > 0 {
        retire_who_waited(game, today, season);
    }
    if youngsters_leave_at_21() {
        for index in 0..game.players.len() {
            let player = &game.players[index];
            if past_the_academy(player, today)
                && (a_tier(player) || was_bought(player) || protected(player))
            {
                game.players[index].squad_role = SquadRole::Senior;
                crate::squad_probe::graduated(game, index);
            }
        }
    }
}

/// Once the clubs have planned, and so had a last chance to promote one: the other youngsters of
/// 21 leave the game, with a club or without.
pub(crate) fn after_the_clubs_planned(game: &mut Game, today: NaiveDate, season: u32) {
    if !youngsters_leave_at_21() {
        return;
    }
    let leavers: Vec<usize> = (0..game.players.len())
        .filter(|&index| past_the_academy(&game.players[index], today))
        .collect();
    crate::aging::leave_the_game(game, &leavers, "leave21", today, season);
}

/// A recruit is 14 on the day he joins, not 13 with his birthday still to come this year.
pub(crate) fn at_least_recruit_age(recruit: &mut Player, today: NaiveDate) {
    let age = domain::age::age_on_or_unknown(today, &recruit.date_of_birth);
    if youngsters_leave_at_21()
        && age < RECRUIT_AGE as i32
        && let Some(born) = crate::contracts::parse_contract_date(&recruit.date_of_birth)
        && let Some(earlier) = born.with_year(born.year() - 1)
    {
        recruit.date_of_birth = earlier.format("%Y-%m-%d").to_string();
    }
}

/// The wage a player his club wants, and may not pay what he asks, accepts today: the most the
/// board's rule lets it pay him. None when the rule is off, his contract has longer to run, or
/// not even the minimum is allowed.
pub(crate) fn wage_he_settles_for(
    facts: &ClubWageFacts,
    team: &Team,
    player: &Player,
    ask: u32,
    days_left: i64,
) -> Option<u32> {
    if RULES.accept == 0 || days_left > RULES.accept {
        return None;
    }
    facts
        .most_it_may_pay(team, player, ask, RULES.accept_room > 0)
        .or_else(|| {
            (RULES.accept_keep > 0)
                .then(|| facts.most_it_may_pay(team, player, ask.min(player.wage()), false))
                .flatten()
        })
}

fn days_without_a_club(player: &Player, today: NaiveDate) -> Option<i64> {
    memory()
        .free_since
        .get(&player.id)
        .map(|since| (today - *since).num_days())
}

/// The wage `player` joins `team` for, or None when the club's bill is above its budget and he
/// does not take the minimum. What the board allows is still the caller's question.
pub(crate) fn wage_to_join(
    facts: &ClubWageFacts,
    team: &Team,
    player: &Player,
    today: NaiveDate,
) -> Option<u32> {
    let ask = crate::contracts::expected_wage(player, team, today);
    let minimum = crate::contracts::MINIMUM_DEFAULT_WAGE as u32;
    if RULES.thrift == 0 || ask <= minimum || !facts.over_budget(team) {
        return Some(ask);
    }
    days_without_a_club(player, today)
        .is_some_and(|days| days >= RULES.thrift)
        .then_some(minimum)
}

/// Once nobody else could come: the first of `candidates` a club over its budget needs for the
/// squad floor, and what he asks.
pub(crate) fn needed_at_any_wage(
    game: &Game,
    team: &Team,
    candidates: &[usize],
) -> Option<(usize, u32)> {
    if RULES.thrift == 0 {
        return None;
    }
    let today = game.clock.current_date.date_naive();
    let facts = ClubWageFacts::of(game, &team.id);
    candidates.iter().find_map(|&index| {
        let player = &game.players[index];
        let ask = crate::contracts::expected_wage(player, team, today);
        facts
            .needs_him_for_the_floor(team, player)
            .then_some((index, ask))
    })
}

/// The years a free agent gets when squad planning signs him.
pub(crate) fn years_for_a_signing(player: &Player, today: NaiveDate) -> u32 {
    let years = crate::contracts::expected_contract_years(player, today);
    let too_short = RULES.horizon > 0
        && crate::contracts::contract_end_after(today, years).is_some_and(|end| {
            (end - today).num_days() <= crate::ai_contracts::RENEWAL_HORIZON_DAYS
        });
    years + u32::from(too_short)
}

/// Whether `team` is among the lowest `percent` of the AI's clubs by reputation.
fn is_lower(game: &Game, team: &Team, percent: i64) -> bool {
    let user = game.manager.team_id.as_deref();
    if user == Some(team.id.as_str()) {
        return false;
    }
    let (mut clubs, mut below) = (0, 0);
    for other in &game.teams {
        if Some(other.id.as_str()) != user {
            clubs += 1;
            below += i64::from((other.reputation, &other.id) < (team.reputation, &team.id));
        }
    }
    below * 100 < clubs * percent
}

fn weakest_senior(game: &Game, team: &Team, group: &Position) -> Option<u8> {
    game.players
        .iter()
        .filter(|player| player.team_id.as_deref() == Some(team.id.as_str()))
        .filter(|player| player.squad_role == SquadRole::Senior)
        .filter(|player| player.position.to_group_position() == *group)
        .map(|player| player.ovr)
        .min()
}

/// The next season end, as the last one says: a year after it, or mid-April before there is one.
fn next_season_end(game: &Game) -> NaiveDate {
    let today = game.clock.current_date.date_naive();
    let from_the_last = game
        .last_season_rollover_on
        .as_deref()
        .and_then(crate::contracts::parse_contract_date)
        .and_then(|last| last.checked_add_months(Months::new(12)));
    let next = from_the_last.unwrap_or_else(|| {
        let this_year = NaiveDate::from_ymd_opt(today.year(), 4, 15).expect("a date");
        if this_year >= today {
            this_year
        } else {
            this_year + Months::new(12)
        }
    });
    next.max(today)
}

/// Whom `team` may sign for `group`, best first: the free agents, and for a lower club the other
/// AI clubs' youngsters in their last academy season who would leave the game at its end and are
/// better than its weakest senior.
pub(crate) fn can_be_signed(game: &Game, team: &Team, group: &Position) -> Vec<usize> {
    let mut candidates = free_agents_best_first(game, group);
    if RULES.lastyear == 0 || !is_lower(game, team, RULES.lastyear) {
        return candidates;
    }
    let weakest = weakest_senior(game, team, group);
    let user = game.manager.team_id.as_deref();
    let end = next_season_end(game);
    let youngsters = game.players.iter().enumerate().filter(|(_, player)| {
        let owner = player.contract_club_id();
        past_the_academy(player, end)
            && player.position.to_group_position() == *group
            && owner.is_some()
            && owner == player.team_id.as_deref()
            && owner != Some(team.id.as_str())
            && owner != user
            && !a_tier(player)
            && !protected(player)
            && weakest.is_none_or(|ovr| player.ovr > ovr)
    });
    candidates.extend(youngsters.map(|(index, _)| index));
    // The order of `free_agents_best_first`.
    candidates.sort_by(|left, right| {
        let (left, right) = (&game.players[*left], &game.players[*right]);
        right
            .injury
            .is_none()
            .cmp(&left.injury.is_none())
            .then(right.ovr.cmp(&left.ovr))
            .then_with(|| left.id.cmp(&right.id))
    });
    candidates
}

/// Before a signing: a youngster taken in his last academy season leaves his club for nothing.
pub(crate) fn let_go_first(game: &mut Game, index: usize, to: &Team) {
    if game.players[index].team_id.is_none() {
        return;
    }
    crate::squad_probe::picked(game, index, to);
    crate::contracts::release_player_contract(
        game,
        index,
        ContractReleaseReason::ManagerTermination { severance_cost: 0 },
    );
}

/// Whether the best man the club can sign and pay takes the gap from its best youngster: he is
/// rated higher, and the youngster has no more potential than he has.
fn someone_better_can_be_signed(
    game: &Game,
    team: &Team,
    youngster: usize,
    candidates: &[usize],
) -> bool {
    let today = game.clock.current_date.date_naive();
    let facts = ClubWageFacts::of(game, &team.id);
    let youngster = &game.players[youngster];
    candidates
        .iter()
        .map(|&index| &game.players[index])
        .find(|candidate| {
            wage_to_join(&facts, team, candidate, today)
                .is_some_and(|wage| facts.verdict(team, candidate, wage).permits())
        })
        .is_some_and(|candidate| {
            candidate.ovr > youngster.ovr && youngster.potential <= candidate.potential
        })
}

/// The club's best youngster of this group who is old enough to be promoted for a gap.
pub(crate) fn promotable_youngster(game: &Game, team_id: &str, group: &Position) -> Option<usize> {
    let today = game.clock.current_date.date_naive();
    best_academy_player_of(game, team_id, group, |player| {
        RULES.promote_age == 0
            || i64::from(domain::age::age_on_or_unknown(today, &player.date_of_birth))
                >= RULES.promote_age
    })
}

/// Once nobody else could come: the youngster too young to be promoted for a gap, when the club
/// is under the squad floor in this group or in all.
pub(crate) fn too_young_but_needed(game: &Game, team: &Team, group: &Position) -> Option<usize> {
    let short = RULES.promote_age > 0
        && squad_shortfall(game, &team.id)
            .iter()
            .any(|(shortage, _)| match shortage {
                Shortage::Group(short_of) => short_of == group,
                Shortage::Seniors => true,
            });
    short
        .then(|| best_academy_player(game, &team.id, group))
        .flatten()
}

/// The club's youngster for the gap, unless the rule gives it to someone it can sign.
pub(crate) fn youngster_for(game: &Game, team: &Team, group: &Position) -> Option<usize> {
    let youngster = promotable_youngster(game, &team.id, group)?;
    let loses_it = RULES.gap > 0
        && someone_better_can_be_signed(game, team, youngster, &can_be_signed(game, team, group));
    (!loses_it).then_some(youngster)
}

/// The lower clubs among `clubs` each look for one man better than their weakest senior in his
/// group, or with A-tier potential. The A tier comes first, by rating or potential, then the fit
/// before the injured, the higher rating and the higher potential.
pub(crate) fn lower_clubs_look(game: &mut Game, clubs: &[String]) {
    if RULES.weekly == 0 {
        return;
    }
    crate::squad_probe::place("search", "search");
    for team_id in clubs {
        let Some(team) = game.teams.iter().find(|team| &team.id == team_id).cloned() else {
            continue;
        };
        if is_lower(game, &team, RULES.weekly) {
            look_for_one(game, &team);
        }
    }
}

/// Whether the weekly search may take him: a free agent who has waited long enough.
fn waited_for_the_search(player: &Player, today: NaiveDate) -> bool {
    RULES.weekly_wait == 0
        || days_without_a_club(player, today).is_some_and(|days| days >= RULES.weekly_wait)
}

fn look_for_one(game: &mut Game, team: &Team) {
    let seniors: usize = senior_counts(game, &team.id).iter().sum();
    if RULES.weekly_squad > 0 && seniors as i64 >= RULES.weekly_squad {
        return;
    }
    if RULES.weekly_cash > 0 && team.finance < 0 {
        return;
    }
    let today = game.clock.current_date.date_naive();
    let facts = ClubWageFacts::of(game, &team.id);
    let allowed = |verdict: WagePolicyVerdict| {
        verdict == WagePolicyVerdict::WithinPolicy || RULES.weekly_waiver > 0 && verdict.permits()
    };
    let mut wanted: Vec<(usize, &Position)> = Vec::new();
    for (group, _) in &MIN_PLAYERS_PER_GROUP {
        let weakest = weakest_senior(game, team, group);
        wanted.extend(
            can_be_signed(game, team, group)
                .into_iter()
                .filter(|&index| {
                    let player = &game.players[index];
                    waited_for_the_search(player, today)
                        && (player.potential >= A_TIER_MIN_RATING
                            || weakest.is_none_or(|ovr| player.ovr > ovr))
                })
                .map(|index| (index, group)),
        );
    }
    let worth = |index: usize| {
        let player = &game.players[index];
        (
            a_tier(player),
            player.injury.is_none(),
            player.ovr,
            player.potential,
        )
    };
    wanted.sort_by(|(left, _), (right, _)| {
        worth(*right)
            .cmp(&worth(*left))
            .then_with(|| game.players[*left].id.cmp(&game.players[*right].id))
    });
    let found = wanted.into_iter().find_map(|(index, group)| {
        let wage = wage_to_join(&facts, team, &game.players[index], today)?;
        allowed(facts.verdict(team, &game.players[index], wage)).then_some((index, group, wage))
    });
    let Some((index, group, ask)) = found else {
        return;
    };
    let gap = crate::squad_probe::before_filling(game, team, group);
    let years = years_for_a_signing(&game.players[index], today);
    let_go_first(game, index, team);
    match crate::contracts::sign_free_agent(game, index, team, ask, years, today) {
        Ok(()) => {
            game.players[index].squad_role = SquadRole::Senior;
            let brought = Some(BroughtIn::Signed(game.players[index].id.clone()));
            crate::squad_probe::after_filling(game, gap, &brought);
        }
        Err(error) => log::error!("[trial_rules] {} could not sign: {error}", team.id),
    }
}
