//! Throwaway #1739 experiment, shared by live and instant matches.
use crate::{EventType, MatchEvent, PlayerData, Side, TeamData, Zone};
use rand::{Rng, RngExt};
use std::{collections::HashSet, sync::LazyLock};

pub static MINUTES: LazyLock<bool> = LazyLock::new(|| match std::env::var("EXPOSURE") {
    Err(std::env::VarError::NotPresent) => false,
    Ok(name) if name == "control" => false,
    Ok(name) if name == "minutes" => true,
    other => panic!("invalid EXPOSURE: {other:?}"),
});

const CONTACT_SHARE: f64 = 0.25;

pub(crate) fn contact_rate(base: f64, minutes: bool) -> f64 {
    if minutes { base * CONTACT_SHARE } else { base }
}

// Approximately 18 ordinary fouls per 94 minutes in the opening world.
fn minute_rate(base: f64) -> f64 {
    base * (1.0 - CONTACT_SHARE) * 18.0 / 94.0
}

fn exposed_player<'a>(
    teams: [&'a TeamData; 2],
    sent_off: &HashSet<String>,
    slot: usize,
) -> Option<(Side, &'a PlayerData)> {
    let player = teams[slot / 11].players.get(slot % 11)?;
    let side = if slot < 11 { Side::Home } else { Side::Away };
    (!sent_off.contains(&player.id)).then_some((side, player))
}

pub(crate) fn minute_injury(
    teams: [&TeamData; 2],
    sent_off: &HashSet<String>,
    minute: u8,
    zone: Zone,
    base: f64,
    rng: &mut impl Rng,
) -> Option<MatchEvent> {
    if !*MINUTES || base <= 0.0 {
        return None;
    }
    // One slot per tick. A vacancy loses its share instead of taxing the other ten.
    let (side, player) = exposed_player(teams, sent_off, rng.random_range(0..22))?;
    (rng.random_range(0.0..1.0f64) < minute_rate(base) * player.injury_risk)
        .then(|| MatchEvent::new(minute, EventType::Injury, side, zone).with_player(&player.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::full_side;

    /// Given 18 contacts and 94 minutes, when all risks are neutral, then the nominal budget is unchanged.
    #[test]
    fn minutes_redistribute_the_reference_injury_budget() {
        let base = 0.03;
        assert_eq!(contact_rate(base, false), base);
        let expected = 18.0 * contact_rate(base, true) + 94.0 * minute_rate(base);
        assert!((expected - 0.54).abs() < 1e-12);
    }

    /// Given a fragile away keeper, when his slot is drawn, then his own risk counts until dismissal.
    #[test]
    fn minutes_follow_the_current_player_and_exclude_dismissals() {
        let home = full_side("home");
        let mut away = full_side("away");
        let mut off = HashSet::new();
        away.players[0].injury_risk = 2.0;
        let teams = [&home, &away];
        let (side, player) = exposed_player(teams, &off, 11).unwrap();
        assert_eq!(side, Side::Away);
        assert_eq!(player.id, "away_gk");
        assert_eq!(player.injury_risk, 2.0);
        off.insert(player.id.clone());
        assert!(exposed_player(teams, &off, 11).is_none());
        assert_eq!(exposed_player(teams, &off, 10).unwrap().1.id, "home_fwd1");
    }
}
