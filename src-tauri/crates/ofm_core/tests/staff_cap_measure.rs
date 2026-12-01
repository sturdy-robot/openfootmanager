//! One-off measurement of the reputation cap on staff signing (#1490), run with `--nocapture`: a
//! generated standard world and its opening staff market; what each club can sign. Prints numbers.
use chrono::{TimeZone, Utc};
use domain::manager::Manager;
use domain::staff::StaffRole;
use ofm_core::clock::GameClock;
use ofm_core::game::Game;
use ofm_core::generator::{
    definitions::DefinitionSources, generate_world, process_available_staff_market,
};
use ofm_core::player_tier::PlayerTier;
use ofm_core::staff_rating::staff_rating;
use ofm_core::staff_signing::{best_tier_a_club_can_sign, can_sign};
use ofm_core::staff_tier::staff_tier;

#[test]
#[ignore = "a measurement, run by hand with --nocapture"]
fn measure_the_reputation_cap() {
    let (teams, _players, staff) = generate_world(&DefinitionSources::embedded_only());
    let clock = GameClock::new(Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap());
    let manager = Manager::new(
        "mgr".to_string(),
        "A".to_string(),
        "B".to_string(),
        "1980-01-01".to_string(),
        "England".to_string(),
    );
    let mut game = Game::new(clock, manager, teams, vec![], staff, vec![]);
    game.seed = 11;
    process_available_staff_market(&mut game);
    let clubs = game.teams.len();

    let mut ranked: Vec<(String, u32)> = game
        .teams
        .iter()
        .map(|t| (t.id.clone(), t.reputation))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1));
    println!(
        "== {clubs} clubs; reputation best {} median {} worst {}",
        ranked[0].1,
        ranked[clubs / 2].1,
        ranked[clubs - 1].1
    );

    let mut by_best = [0usize; 3];
    for (id, _) in &ranked {
        match best_tier_a_club_can_sign(&game.teams, id) {
            PlayerTier::S => by_best[0] += 1,
            PlayerTier::A => by_best[1] += 1,
            _ => by_best[2] += 1,
        }
    }
    println!(
        "clubs by best signable tier: S {} A {} B-and-below {}",
        by_best[0], by_best[1], by_best[2]
    );

    // The opening pool, per role, by tier.
    let pool_tiers = |role: &StaffRole| -> Vec<PlayerTier> {
        game.staff
            .iter()
            .filter(|m| m.team_id.is_none() && &m.role == role)
            .map(|m| staff_tier(role, staff_rating(m)))
            .collect()
    };
    for role in StaffRole::ALL.iter() {
        let tiers = pool_tiers(role);
        let count = |tier: PlayerTier| tiers.iter().filter(|t| **t == tier).count();
        println!(
            "{role:?} opening pool {}: S {} A {} B {} rest {}",
            tiers.len(),
            count(PlayerTier::S),
            count(PlayerTier::A),
            count(PlayerTier::B),
            count(PlayerTier::Rest)
        );
    }

    // What clubs at chosen ranks can sign, per role.
    for rank in [0usize, 43, 44, 100, 175, 176, 300, clubs - 1] {
        let (id, reputation) = &ranked[rank];
        let signable: Vec<String> = StaffRole::ALL
            .iter()
            .map(|role| {
                let tiers = pool_tiers(role);
                let n = tiers
                    .iter()
                    .filter(|t| can_sign(&game.teams, id, **t))
                    .count();
                format!("{role:?} {n}/{}", tiers.len())
            })
            .collect();
        println!(
            "rank {rank:3} (reputation {reputation}): can sign {}",
            signable.join(", ")
        );
    }
    // The bottom club signs someone in every role.
    let (bottom, _) = &ranked[clubs - 1];
    for role in StaffRole::ALL.iter() {
        let n = pool_tiers(role)
            .iter()
            .filter(|t| can_sign(&game.teams, bottom, **t))
            .count();
        assert!(n > 0, "the bottom club can sign nobody as {role:?}");
    }
}
