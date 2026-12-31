//! Shared by the two goal measurements so export and replay select the same worlds.

pub(super) const STREAMS_PER_WORLD: u64 = 1_000_000;

pub(super) fn seasons() -> u32 {
    let setting =
        std::env::var_os("SEASONS").map(|s| s.into_string().expect("SEASONS must be UTF-8"));
    duration(setting.as_deref())
}

fn duration(value: Option<&str>) -> u32 {
    match value {
        None | Some("10") => 10,
        Some("20") => 20,
        _ => panic!("SEASONS must be 10 or 20"),
    }
}

pub(super) fn windows(seasons: u32) -> &'static [(u32, u32)] {
    if seasons == 20 {
        &[(1, 10), (6, 10), (10, 20), (1, 20)]
    } else {
        &[(1, 10)]
    }
}

/// Given no duration override, when planning the jobs, then the original ten seasons remain.
#[test]
fn the_default_run_keeps_the_original_replay() {
    assert_eq!(windows(duration(None)), &[(1, 10)]);
}

/// Given a longer run, when planning replays, then the late fall and second decade are isolated.
#[test]
fn the_long_run_keeps_both_decades_and_the_late_comparison() {
    assert_eq!(
        windows(duration(Some("20"))),
        &[(1, 10), (6, 10), (10, 20), (1, 20)]
    );
}

pub(super) fn pair() -> [u64; 2] {
    let setting = std::env::var_os("SEEDS").map(|s| s.into_string().expect("SEEDS must be UTF-8"));
    parse(setting.as_deref()).expect("SEEDS must be two distinct replayable seeds, e.g. 3,4")
}

fn parse(setting: Option<&str>) -> Option<[u64; 2]> {
    let (first, second) = setting.unwrap_or("1,2").split_once(',')?;
    let seeds: [u64; 2] = [first.trim().parse().ok()?, second.trim().parse().ok()?];
    // Replay gives each world a million consecutive match streams.
    for seed in seeds {
        seed.checked_mul(STREAMS_PER_WORLD)?
            .checked_add(STREAMS_PER_WORLD - 1)?;
    }
    (seeds[0] != seeds[1]).then_some(seeds)
}

/// Given no override, when choosing worlds, then the original pair is preserved.
#[test]
fn the_default_pair_reproduces_round_four() {
    assert_eq!(parse(None), Some([1, 2]));
}

/// Given a confirmation pair, when choosing worlds, then both IDs retain their order.
#[test]
fn the_requested_pair_replaces_both_worlds() {
    assert_eq!(parse(Some("3,4")), Some([3, 4]));
}

/// Given the same world twice, when choosing worlds, then one sample cannot count twice.
#[test]
fn duplicate_worlds_are_rejected() {
    assert_eq!(parse(Some("3,3")), None);
}

/// Given a malformed override, when choosing worlds, then no default or partial pair runs.
#[test]
fn invalid_pairs_are_rejected() {
    for value in ["", "3", "3,", "3,4,5", "3,x", "3,18446744073709551615"] {
        assert_eq!(parse(Some(value)), None, "{value:?}");
    }
}
