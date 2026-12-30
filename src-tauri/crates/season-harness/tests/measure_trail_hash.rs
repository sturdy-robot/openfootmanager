//! The fingerprint of a run with no probe in it, for `measure_youth_free_agents` with
//! `OFM_MEASURE_TRAIL=1` to be compared with. It uses nothing the probe adds, so this file can be
//! copied to a tree without it.
//!
//! `OFM_MEASURE_SEED=1 OFM_MEASURE_SEASONS=2 cargo test --release -p season-harness --test measure_trail_hash -- --ignored --nocapture`

use std::hash::{DefaultHasher, Hash, Hasher};

use season_harness::driver::{RunOptions, run_seasons};
use season_harness::fingerprint::{Cadence, Trail};
use season_harness::worlds::WorldSpec;

fn number_from(name: &str, otherwise: u32) -> u32 {
    std::env::var(name).map_or(otherwise, |value| {
        value.parse().expect("the setting is a number")
    })
}

#[test]
#[ignore = "prints a hash to compare across trees"]
fn the_trail_of_an_unwatched_run() {
    let seed = number_from("OFM_MEASURE_SEED", 1);
    let seasons = number_from("OFM_MEASURE_SEASONS", 2);
    let mut game = WorldSpec::shipped(u64::from(seed))
        .build()
        .expect("the world builds");
    let mut trail = Trail::new(Cadence::Weekly);
    run_seasons(&mut game, RunOptions::seasons(seasons), &mut trail).expect("the seasons play");
    let mut hasher = DefaultHasher::new();
    trail.text().hash(&mut hasher);
    eprintln!(
        "TRAIL seed={seed} seasons={seasons} {:016x}",
        hasher.finish()
    );
}
