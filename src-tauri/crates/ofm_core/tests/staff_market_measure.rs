//! One-off measurement of the standing staff market (#1490), run with `--nocapture`: a generated
//! standard world, a year of daily upkeep, and a synthetic demand of hires from the pool. Not a
//! test of behaviour: it prints numbers.
use chrono::{TimeZone, Utc};
use domain::manager::Manager;
use domain::staff::{Staff, StaffRole};
use ofm_core::clock::GameClock;
use ofm_core::game::Game;
use ofm_core::generator::{
    definitions::DefinitionSources, generate_world, process_available_staff_market,
};
use ofm_core::staff_rating::staff_rating;
use ofm_core::staff_tier::staff_tier;

fn pool<'a>(game: &'a Game, role: &'a StaffRole) -> Vec<&'a Staff> {
    game.staff
        .iter()
        .filter(|member| member.team_id.is_none() && &member.role == role)
        .collect()
}

fn tiers(game: &Game, role: &StaffRole) -> String {
    let (mut s, mut a, mut b, mut rest) = (0, 0, 0, 0);
    for member in pool(game, role) {
        match staff_tier(role, staff_rating(member)) {
            ofm_core::player_tier::PlayerTier::S => s += 1,
            ofm_core::player_tier::PlayerTier::A => a += 1,
            ofm_core::player_tier::PlayerTier::B => b += 1,
            _ => rest += 1,
        }
    }
    format!("S {s} A {a} B {b} rest {rest}")
}

fn run(label: &str, hires_per_role_per_day: f64) {
    let (teams, players, staff) = generate_world(&DefinitionSources::embedded_only());
    let clubs = teams.len();
    let clock = GameClock::new(Utc.with_ymd_and_hms(2026, 7, 1, 12, 0, 0).unwrap());
    let manager = Manager::new(
        "mgr".to_string(),
        "A".to_string(),
        "B".to_string(),
        "1980-01-01".to_string(),
        "England".to_string(),
    );
    let club_id = teams[0].id.clone();
    let _ = players;
    let mut game = Game::new(clock, manager, teams, vec![], staff, vec![]);
    game.seed = 11;
    println!(
        "== {label}: {clubs} clubs, {} staff in the game",
        game.staff.len()
    );
    process_available_staff_market(&mut game);
    for role in StaffRole::ALL.iter() {
        println!(
            "{label} {role:?} at the start: pool {}; tiers: {}",
            pool(&game, role).len(),
            tiers(&game, role)
        );
    }
    let mut min = [usize::MAX; 4];
    let mut owed = [0.0f64; 4];
    let mut hired = [0usize; 4];
    for day in 0..365 {
        process_available_staff_market(&mut game);
        for (index, role) in StaffRole::ALL.iter().enumerate() {
            owed[index] += hires_per_role_per_day;
            while owed[index] >= 1.0 {
                owed[index] -= 1.0;
                // The best candidate goes first: a club in need takes the best it can find.
                let best = game
                    .staff
                    .iter()
                    .enumerate()
                    .filter(|(_, member)| member.team_id.is_none() && &member.role == role)
                    .max_by_key(|(_, member)| staff_rating(member))
                    .map(|(position, _)| position);
                if let Some(position) = best {
                    game.staff[position].team_id = Some(club_id.clone());
                    hired[index] += 1;
                }
            }
            min[index] = min[index].min(pool(&game, role).len());
        }
        if day % 91 == 0 || day == 364 {
            let sizes: Vec<String> = StaffRole::ALL
                .iter()
                .map(|role| format!("{role:?} {}", pool(&game, role).len()))
                .collect();
            println!("day {day:3}: pool {}", sizes.join(", "));
        }
        game.clock.advance_days(1);
    }
    for (index, role) in StaffRole::ALL.iter().enumerate() {
        println!(
            "{label} {role:?}: hired {} in the year, smallest pool {}, end pool {}; tiers at the end: {}",
            hired[index],
            min[index],
            pool(&game, role).len(),
            tiers(&game, role)
        );
    }
}

#[test]
#[ignore = "a measurement, run by hand with --nocapture"]
fn measure_the_standing_staff_market() {
    run(
        "planned demand (10% of the clubs per role per season)",
        44.0 / 365.0,
    );
    run("heavy demand (one hire per role per day)", 1.0);
}
