//! Scratch (job wboard-3-q1-30dec): what the board's charge reads, and a weekly trace of it.
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use domain::date::Day;
use domain::league::CompetitionType;

use super::{FinanceHealth, FinanceHealthLevel as Level, most_severe_level};
use crate::game::Game;

fn variant() -> u8 {
    static VARIANT: OnceLock<u8> = OnceLock::new();
    *VARIANT.get_or_init(|| match std::env::var("OFM_MONEY").as_deref() {
        Err(_) | Ok("V0") => 0,
        Ok("V1") => 1,
        Ok("V2") => 2,
        Ok("V3") => 3,
        Ok(other) => panic!("no variant {other}"),
    })
}

pub(super) fn charged_level(health: &FinanceHealth) -> Level {
    let wages = health.wage_budget_status;
    let cash = health.runway_status;
    let above_110 = matches!(wages, Level::Critical);
    let only_above = |charged: bool| if charged { wages } else { Level::Stable };
    match variant() {
        1 => most_severe_level(only_above(above_110), cash),
        2 => cash,
        3 => {
            let waived = health.cash_runway_weeks.is_none_or(|weeks| weeks > 12)
                || health.projected_weekly_net > 0;
            most_severe_level(only_above(above_110 && !waived), cash)
        }
        _ => health.overall(),
    }
}

fn trace_mode() -> Option<&'static str> {
    static MODE: OnceLock<Option<String>> = OnceLock::new();
    MODE.get_or_init(|| std::env::var("OFM_TRACE_MONEY").ok()).as_deref()
}

pub(super) fn used_by_stint(game: &Game) -> HashMap<u64, u32> {
    if trace_mode().is_none() {
        return HashMap::new();
    }
    game.board.stints.iter().map(|s| (s.id, s.finance_used)).collect()
}

pub(super) fn trace(
    game: &Game,
    posted: &HashSet<String>,
    today: Day,
    before: &HashMap<u64, u32>,
    health_of: impl Fn(&Game, &str) -> Option<FinanceHealth>,
) {
    let Some(mode) = trace_mode() else { return };
    let ours: HashSet<&String> = game
        .competitions
        .iter()
        .filter(|l| {
            l.kind == CompetitionType::League
                && matches!(l.country_id.as_deref(), Some("ENG") | Some("PT"))
        })
        .flat_map(|l| l.participant_ids.iter())
        .collect();
    let mut clubs: Vec<&String> = posted.iter().collect();
    clubs.sort_unstable();
    for club in clubs {
        let wanted = match mode {
            "user" => game.manager.team_id.as_deref() == Some(club.as_str()),
            _ => ours.contains(club),
        };
        if !wanted {
            continue;
        }
        let Some(stint) = game
            .board
            .stints
            .iter()
            .find(|s| s.ended_on.is_none() && s.club_id == *club)
        else {
            continue;
        };
        if mode == "user" && stint.manager_id != game.manager.id {
            continue;
        }
        let (Some(h), Some(team)) = (health_of(game, club), game.teams.iter().find(|t| t.id == *club))
        else {
            continue;
        };
        println!(
            "WEEK {} {} {} {} {} {} {} {} {} {} {:?} {:?} {:?} {:?}",
            today.to_iso(),
            club,
            stint.id,
            stint.finance_used - before.get(&stint.id).copied().unwrap_or(stint.finance_used),
            stint.finance_used,
            h.weekly_wage_spend,
            team.wage_budget,
            team.finance,
            h.projected_weekly_net,
            h.cash_runway_weeks.map_or("-".to_string(), |w| w.to_string()),
            h.wage_budget_status,
            h.runway_status,
            h.overall(),
            charged_level(&h),
        );
    }
}
