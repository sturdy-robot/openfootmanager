//! Scratch, print-only: a weekly trace of what the board's charge reads. Changes nothing.
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use domain::date::Day;
use domain::league::CompetitionType;

use super::FinanceHealth;
use crate::game::Game;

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
            h.held_against_the_manager(),
        );
    }
}
