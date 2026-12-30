//! Disposable #1680 experiments. One policy per process, including the nightly reproduction.
use domain::player::Player;
use std::{cell::RefCell, collections::HashMap, sync::LazyLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rehab {
    Control,
    Half,
    TwoThirds,
    FinalWeek,
    Quarter,
}

fn setting(key: &str) -> String {
    match std::env::var(key) {
        Err(std::env::VarError::NotPresent) => "control".into(),
        Ok(value) => value,
        Err(error) => panic!("invalid {key}: {error}"),
    }
}

pub static REHAB: LazyLock<Rehab> = LazyLock::new(|| match setting("REHAB").as_str() {
    "control" => Rehab::Control,
    "half" => Rehab::Half,
    "two_thirds" => Rehab::TwoThirds,
    "final_week" => Rehab::FinalWeek,
    "quarter" => Rehab::Quarter,
    other => panic!("invalid REHAB: {other}"),
});

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpeningKeeper {
    #[default]
    Control,
    Senior,
    Prime,
}

pub static OPENING_GK: LazyLock<OpeningKeeper> =
    LazyLock::new(|| match setting("OPENING_GK").as_str() {
        "control" => OpeningKeeper::Control,
        "senior" => OpeningKeeper::Senior,
        "prime" => OpeningKeeper::Prime,
        other => panic!("invalid OPENING_GK: {other}"),
    });

pub fn settings() -> String {
    let rehab = match *REHAB {
        Rehab::Control => "control",
        Rehab::Half => "half",
        Rehab::TwoThirds => "two_thirds",
        Rehab::FinalWeek => "final_week",
        Rehab::Quarter => "quarter",
    };
    let exposure = if *engine::exposure::MINUTES {
        "minutes"
    } else {
        "control"
    };
    let keeper = match *OPENING_GK {
        OpeningKeeper::Control => "control",
        OpeningKeeper::Senior => "senior",
        OpeningKeeper::Prime => "prime",
    };
    format!("REHAB={rehab} EXPOSURE={exposure} OPENING_GK={keeper}")
}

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
    goals: bool,
    wear: [Wear; 4],
    keepers: HashMap<(String, String), KeeperChoice>,
    pub players: HashMap<String, PlayerSeason>,
    pub kickoffs: HashMap<String, Vec<Kickoff>>,
    pub injuries: HashMap<String, u32>,
}

#[derive(Default)]
pub struct Wear {
    pub recruits: u64,
    pub minutes: u64,
    pub injuries: u64,
    pub injured_ticks: u64,
    pub lost: u64,
    pub gained: u64,
}

// Keep gains across rollovers. The goals probe verifies its own XIs by replaying
// fixtures on copies, so recording kickoffs here would count those twice.
pub fn start_goals() {
    SEASON.with_borrow_mut(|slot| {
        *slot = Some(Measurements {
            goals: true,
            ..Default::default()
        })
    });
}

pub fn replay_without_capture(replay: impl FnOnce()) {
    let real = finish_season();
    replay();
    SEASON.with_borrow_mut(|slot| *slot = real);
}

pub fn observe_entry(player: &Player) {
    record(|s| {
        s.player(&player.id).entry.get_or_insert(player.ovr);
    });
}

pub struct KeeperChoice {
    pub starter: [f64; 5],
    pub pool: Vec<[f64; 5]>,
}

pub fn take_keepers() -> HashMap<(String, String), KeeperChoice> {
    SEASON.with_borrow_mut(|slot| {
        slot.as_mut()
            .map(|s| std::mem::take(&mut s.keepers))
            .unwrap_or_default()
    })
}

pub fn take_wear() -> [Wear; 4] {
    SEASON.with_borrow_mut(|slot| {
        slot.as_mut()
            .map(|s| std::mem::take(&mut s.wear))
            .unwrap_or_default()
    })
}

fn wear(player: &Player, update: impl FnOnce(&mut Wear)) {
    record(|s| {
        if s.goals {
            update(&mut s.wear[crate::squad_floor::group_index(&player.natural_position)]);
        }
    });
}

pub(crate) fn club_minutes(player: &Player, minutes: u8, before: u8) {
    wear(player, |row| {
        row.minutes += u64::from(minutes);
        row.gained += u64::from(player.fitness.saturating_sub(before));
    });
}

pub(crate) fn club_injury(player: &Player) {
    wear(player, |row| row.injuries += 1);
}

pub(crate) fn youth_signing(player: &Player) {
    wear(player, |row| row.recruits += 1);
}

pub(crate) fn injury_day(player: &Player, before: u8) {
    wear(player, |row| {
        row.injured_ticks += 1;
        row.lost += u64::from(before.saturating_sub(player.fitness));
    });
}

#[derive(Default)]
pub struct PlayerSeason {
    pub entry: Option<u8>,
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

    fn sources(&mut self, player: &Player) -> [f64; 5] {
        let row = self.player(&player.id);
        let first = i32::from(*row.entry.get_or_insert(player.ovr));
        let residual = i32::from(player.ovr) - first - row.training - row.loans - row.aging;
        [first, row.training, row.loans, row.aging, residual].map(f64::from)
    }

    fn keeper_choice(&mut self, fixture: &str, team: &engine::TeamData, club: &[&Player]) {
        let Some(keeper) = team
            .players
            .iter()
            .find(|p| p.position == engine::Position::Goalkeeper)
        else {
            return;
        };
        let Some(player) = club.iter().find(|p| p.id == keeper.id) else {
            return;
        };
        let starter = self.sources(player);
        let pool = crate::match_day_eligibility::eligible_among(club)
            .into_iter()
            .filter(|p| p.natural_position == domain::player::Position::Goalkeeper)
            .map(|p| self.sources(p))
            .collect();
        self.keepers.insert(
            (fixture.to_owned(), team.id.clone()),
            KeeperChoice { starter, pool },
        );
    }
}

pub(crate) fn kickoff(
    fixture: &str,
    date: chrono::NaiveDate,
    team: &engine::TeamData,
    club: &[&Player],
) {
    record(|season| {
        if season.goals {
            season.keeper_choice(fixture, team, club);
            return;
        }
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
        row.entry.get_or_insert(before);
        row.sessions += 1;
        row.high += u32::from(high);
        row.training += i32::from(player.ovr) - i32::from(before);
    });
}

pub(crate) fn loan(player: &Player, before: u8) {
    record(|season| {
        let row = season.player(&player.id);
        row.entry.get_or_insert(before);
        row.loans += i32::from(player.ovr) - i32::from(before);
    });
}

pub(crate) fn aging(player: &Player, before: u8) {
    record(|season| {
        let row = season.player(&player.id);
        row.entry.get_or_insert(before);
        row.aging += i32::from(player.ovr) - i32::from(before);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Given a long trace, when closing a year, then wear clears while player growth carries forward.
    #[test]
    fn wear_is_annual_and_growth_is_cumulative() {
        let mut player = crate::world::test_fixtures::player_at("p", "club", "2030-06-30");
        player.ovr = 70;
        player.fitness = 65;
        start_goals();
        session(&player, 68, false);
        club_minutes(&player, 90, 64);
        club_injury(&player);
        injury_day(&player, 66);
        let year = take_wear();
        let row = &year[crate::squad_floor::group_index(&player.natural_position)];
        assert_eq!(
            (
                row.minutes,
                row.injuries,
                row.injured_ticks,
                row.lost,
                row.gained
            ),
            (90, 1, 1, 1, 1)
        );
        assert!(
            take_wear()
                .iter()
                .all(|x| x.minutes == 0 && x.injuries == 0)
        );
        replay_without_capture(|| session(&player, 50, true));
        let mut data = finish_season().unwrap();
        assert_eq!(data.sources(&player), [68., 2., 0., 0., 0.]);
        assert!(data.kickoffs.is_empty());
    }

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
