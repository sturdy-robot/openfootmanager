//! Disposable #1680 experiments. One policy per process, including the nightly reproduction.
use domain::player::Player;
use std::{cell::RefCell, collections::HashMap, sync::LazyLock};

fn enabled(key: &str, arm: &str) -> bool {
    match std::env::var(key) {
        Err(std::env::VarError::NotPresent) => false,
        Ok(value) if value == "control" => false,
        Ok(value) if value == arm => true,
        other => panic!("invalid {key}: {other:?}"),
    }
}

pub static REHAB: LazyLock<bool> = LazyLock::new(|| enabled("REHAB", "quarter"));
pub static INTAKE: LazyLock<bool> = LazyLock::new(|| enabled("INTAKE", "outfield"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Control,
    Rested,
    Individual,
    EarlyWeek,
    Reserves,
}

pub static ARM: LazyLock<Arm> = LazyLock::new(|| match std::env::var("ARM") {
    Err(std::env::VarError::NotPresent) => Arm::Control,
    Ok(name) => parse(&name),
    Err(error) => panic!("invalid ARM: {error}"),
});

fn parse(name: &str) -> Arm {
    match name {
        "control" => Arm::Control,
        "rested" => Arm::Rested,
        "individual" => Arm::Individual,
        "early_week" => Arm::EarlyWeek,
        "reserves" => Arm::Reserves,
        _ => panic!("unknown ARM: {name:?}"),
    }
}

impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Control => "control",
            Self::Rested => "rested",
            Self::Individual => "individual",
            Self::EarlyWeek => "early_week",
            Self::Reserves => "reserves",
        }
    }
}

// Only the two ignored probes enable capture. Each simulates synchronously on its test thread.
thread_local! {
    static SEASON: RefCell<Option<Measurements>> = const { RefCell::new(None) };
}

#[derive(Default)]
pub struct Measurements {
    pub players: HashMap<String, PlayerSeason>,
    pub kickoffs: HashMap<String, Vec<Kickoff>>,
    pub injuries: HashMap<String, u32>,
}

#[derive(Default)]
pub struct PlayerSeason {
    pub matches: u32,
    pub starts: u32,
    pub sessions: u32,
    pub high: u32,
    pub training: i32,
    pub loans: i32,
    pub aging: i32,
}

pub struct Kickoff {
    pub date: chrono::NaiveDate,
    pub actual: Vec<u8>,
    pub first_choice: Vec<u8>,
    pub ovr_sum: u32,
}

pub fn start_season() {
    SEASON.with_borrow_mut(|slot| *slot = Some(Measurements::default()));
}

pub fn finish_season() -> Option<Measurements> {
    SEASON.with(RefCell::take)
}

fn record(add: impl FnOnce(&mut Measurements)) {
    SEASON.with_borrow_mut(|slot| {
        if let Some(season) = slot {
            add(season);
        }
    });
}

impl Measurements {
    fn player(&mut self, id: &str) -> &mut PlayerSeason {
        self.players.entry(id.to_owned()).or_default()
    }
}

pub(crate) fn kickoff(date: chrono::NaiveDate, team: &engine::TeamData, club: &[&Player]) {
    record(|season| {
        for p in club {
            season.player(&p.id).matches += 1;
        }
        for p in &team.players {
            season.player(&p.id).starts += 1;
        }
        let first = crate::ai_training::likely_starters(&team.formation, club);
        season
            .kickoffs
            .entry(team.id.clone())
            .or_default()
            .push(Kickoff {
                date,
                actual: team.players.iter().map(|p| p.condition).collect(),
                first_choice: first.iter().map(|p| p.condition).collect(),
                ovr_sum: team.players.iter().map(|p| u32::from(p.ovr)).sum(),
            });
    });
}

pub(crate) fn injury(player: &Player) {
    if let Some(club) = &player.team_id {
        record(|season| *season.injuries.entry(club.clone()).or_default() += 1);
    }
}

pub(crate) fn session(player: &Player, before: u8, high: bool) {
    record(|season| {
        let row = season.player(&player.id);
        row.sessions += 1;
        row.high += u32::from(high);
        row.training += i32::from(player.ovr) - i32::from(before);
    });
}

pub(crate) fn loan(player: &Player, before: u8) {
    record(|season| season.player(&player.id).loans += i32::from(player.ovr) - i32::from(before));
}

pub(crate) fn aging(player: &Player, before: u8) {
    record(|season| season.player(&player.id).aging += i32::from(player.ovr) - i32::from(before));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Given a typo, when selecting a run, then it cannot silently become control.
    #[test]
    #[should_panic(expected = "unknown ARM")]
    fn an_unknown_arm_stops_the_run() {
        parse("rest");
    }

    /// Given two sessions, a loan report and a decline, when the player leaves the club,
    /// then changes follow the ID, the injury stays with its club and the next season starts empty.
    #[test]
    fn the_probe_keeps_growth_sources_separate_and_counts_injuries_once() {
        use crate::world::test_fixtures::player_at;
        let mut player = player_at("player", "club", "2030-06-30");
        start_season();
        player.ovr = 61;
        session(&player, 60, true);
        session(&player, 61, false);
        injury(&player);
        player.team_id = Some("other".into());
        player.ovr = 63;
        loan(&player, 61);
        player.ovr = 62;
        aging(&player, 63);
        let season = finish_season().unwrap();
        let row = &season.players["player"];
        assert_eq!((row.training, row.loans, row.aging), (1, 2, -1));
        assert_eq!((row.high, row.sessions), (1, 2));
        assert_eq!(season.injuries["club"], 1);
        start_season();
        assert!(finish_season().unwrap().players.is_empty());
    }
}
