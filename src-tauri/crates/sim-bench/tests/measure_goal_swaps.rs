//! Paired replay of the verified top-flight matches from measure_goals.
use engine::{LiveMatchState, MatchConfig, PlayerData, Position, TeamData};
use rand::{rngs::StdRng, SeedableRng};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

#[path = "../../../tests/support/goal_seeds.rs"]
mod goal_seeds;

/// Given the same ordered pair of opening ranks in the same league,
/// when only one part of both starting sides comes from the later season,
/// then report the lost goals and what the separate swaps leave unexplained.
#[test]
#[ignore = "requires measure_goals exports in GOAL_DIR"]
fn which_inputs_cost_goals() {
    std::thread::scope(|scope| {
        for seed in goal_seeds::pair() {
            scope.spawn(move || {
                for &(from, to) in goal_seeds::windows(goal_seeds::seasons()) {
                    compare(seed, from, to);
                }
            });
        }
    });
}

/// Given a four-man line becoming a two-man line,
/// when borrowing in rank order, then both donors contribute equally.
#[test]
#[ignore = "measurement arithmetic"]
fn four_receivers_use_both_donors() {
    assert_eq!([0, 1, 2, 3].map(|i| donor(i, 4, 2, 0)), [0, 0, 1, 1]);
}

/// Given real exported XIs, when borrowing the late keeper's complete form,
/// then his early identity remains and every outfielder stays unchanged.
#[test]
#[ignore = "requires measure_goals exports in GOAL_DIR"]
fn settled_keepers_leave_the_rest_of_the_team_untouched() {
    let seed = goal_seeds::pair()[0];
    let first = read(seed, 1);
    let last = read(seed, 10);
    let (early, late) = first
        .iter()
        .find_map(|(key, (team, _))| {
            let (later, _) = last.get(key)?;
            [team, later]
                .iter()
                .all(|side| {
                    side.iter().all(|t| {
                        LINES.iter().all(|&p| t.count_position(p) > 0)
                            && t.count_position(Position::Goalkeeper) == 1
                    })
                })
                .then_some((team, later))
        })
        .unwrap();
    let swapped = inputs(early, late, Swap::SettledKeeper, 0);
    for i in 0..2 {
        let donor = late[i]
            .players
            .iter()
            .find(|p| p.position == Position::Goalkeeper)
            .unwrap();
        for (original, after) in early[i].players.iter().zip(&swapped[i].players) {
            if original.position == Position::Goalkeeper {
                let mut expected = donor.clone();
                expected.id.clone_from(&original.id);
                expected.name.clone_from(&original.name);
                expected.ovr = original.ovr;
                assert_eq!(
                    serde_json::to_value(after).unwrap(),
                    serde_json::to_value(expected).unwrap()
                );
            } else {
                assert_eq!(
                    serde_json::to_value(after).unwrap(),
                    serde_json::to_value(original).unwrap()
                );
            }
        }
    }
}

type Pair = [TeamData; 2];
type Rows = BTreeMap<String, (Pair, u16)>;

fn read(seed: u64, year: u32) -> Rows {
    let dir = PathBuf::from(std::env::var_os("GOAL_DIR").unwrap());
    let file = std::fs::File::open(dir.join(format!("{seed}-{year}.jsonl"))).unwrap();
    let mut rows = Rows::new();
    for line in BufReader::new(file).lines() {
        let (key, teams, goals): (String, Pair, u16) =
            serde_json::from_str(&line.unwrap()).unwrap();
        assert!(rows.insert(key, (teams, goals)).is_none());
    }
    rows
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Swap {
    Line(Position),
    Condition,
    Morale,
    Style,
    Dials,
    Fitness,
    Traits,
    Familiarity,
    Roles,
    ShotThree,
    KeeperThree,
    KeeperTraits,
    KeeperCondition,
    SettledKeeper,
    ForwardCondition,
    All,
    Late,
}

const LINES: [Position; 4] = [
    Position::Goalkeeper,
    Position::Defender,
    Position::Midfielder,
    Position::Forward,
];
const SWAPS: [Swap; 20] = [
    Swap::Line(LINES[0]),
    Swap::Line(LINES[1]),
    Swap::Line(LINES[2]),
    Swap::Line(LINES[3]),
    Swap::Condition,
    Swap::Morale,
    Swap::Style,
    Swap::Dials,
    Swap::Fitness,
    Swap::Traits,
    Swap::Familiarity,
    Swap::Roles,
    Swap::ShotThree,
    Swap::KeeperThree,
    Swap::KeeperTraits,
    Swap::KeeperCondition,
    Swap::SettledKeeper,
    Swap::ForwardCondition,
    Swap::All,
    Swap::Late,
];

// Cycle through the rank interval across fixtures. A lone forward borrows
// from both of a pair in turn, avoiding a systematic upgrade.
fn donor(i: usize, receivers: usize, donors: usize, fixture: usize) -> usize {
    (i * donors + fixture % donors) / receivers
}

fn replace(p: &mut PlayerData, q: &PlayerData, swap: Swap) {
    let all =
        swap == Swap::All || (swap == Swap::SettledKeeper && p.position == Position::Goalkeeper);
    if swap == Swap::ShotThree && p.position == Position::Forward {
        p.shooting = q.shooting;
        p.composure = q.composure;
        p.decisions = q.decisions;
    }
    if swap == Swap::KeeperThree && p.position == Position::Goalkeeper {
        p.handling = q.handling;
        p.reflexes = q.reflexes;
        p.positioning = q.positioning;
    }
    if all || swap == Swap::Line(p.position) {
        macro_rules! copy {
            ($($field:ident),*) => { $(p.$field = q.$field;)* };
        }
        copy!(
            pace,
            stamina,
            strength,
            agility,
            passing,
            shooting,
            tackling,
            dribbling,
            defending,
            positioning,
            vision,
            decisions,
            composure,
            aggression,
            teamwork,
            leadership,
            handling,
            reflexes,
            aerial
        );
    }
    if all
        || swap == Swap::Condition
        || (swap == Swap::KeeperCondition && p.position == Position::Goalkeeper)
        || (swap == Swap::ForwardCondition && p.position == Position::Forward)
    {
        p.condition = q.condition;
    }
    if all || swap == Swap::Morale {
        p.morale_factor = q.morale_factor;
    }
    if all || swap == Swap::Fitness {
        p.fitness = q.fitness;
        p.injury_risk = q.injury_risk;
    }
    if all
        || swap == Swap::Traits
        || (swap == Swap::KeeperTraits && p.position == Position::Goalkeeper)
    {
        p.traits.clone_from(&q.traits);
    }
    if all || swap == Swap::Familiarity {
        p.line_familiarity = q.line_familiarity;
    }
    if all || swap == Swap::Roles {
        p.role = q.role;
    }
}

fn inputs(first: &Pair, last: &Pair, swap: Swap, fixture: usize) -> Pair {
    if swap == Swap::Late {
        return last.clone();
    }
    let mut teams = first.clone();
    for (team, late) in teams.iter_mut().zip(last) {
        if matches!(swap, Swap::Style | Swap::All) {
            team.play_style = late.play_style;
        }
        if matches!(swap, Swap::Dials | Swap::All) {
            team.tactics.clone_from(&late.tactics);
        }
        for line in LINES {
            let mut receivers: Vec<_> = team
                .players
                .iter_mut()
                .filter(|p| p.position == line)
                .collect();
            let mut donors: Vec<_> = late.players.iter().filter(|p| p.position == line).collect();
            receivers.sort_by_key(|p| p.ovr);
            donors.sort_by_key(|p| p.ovr);
            let n = receivers.len();
            for (i, p) in receivers.into_iter().enumerate() {
                replace(p, donors[donor(i, n, donors.len(), fixture)], swap);
            }
        }
    }
    teams
}

#[derive(Clone, Copy, Default)]
struct Totals {
    goals: f64,
    shots: f64,
    on: f64,
    draws: f64,
    edge: f64,
}

impl Totals {
    fn add(&mut self, [home, away]: Pair, seed: u64, home_favourite: bool) {
        let mut state =
            LiveMatchState::new(home, away, MatchConfig::default(), vec![], vec![], false);
        let mut rng = StdRng::seed_from_u64(seed);
        while !state.is_finished() {
            state.step_minute(&mut rng);
        }
        let r = state.into_report();
        if r.home_goals == r.away_goals {
            self.draws += 1.;
        } else if (r.home_goals > r.away_goals) == home_favourite {
            self.edge += 3.;
        } else {
            self.edge -= 3.;
        }
        for s in [&r.home_stats, &r.away_stats] {
            self.goals += f64::from(s.goals);
            self.shots += f64::from(s.shots);
            self.on += f64::from(s.shots_on_target);
        }
    }
}

fn compare(seed: u64, from: u32, to: u32) {
    let first = read(seed, from);
    let last = read(seed, to);
    let tag = format!("seed={seed} from=S{from} to=S{to}");
    let mut base = Totals::default();
    let mut arms = [Totals::default(); SWAPS.len()];
    let (mut n, mut actual_first, mut actual_last) = (0_u64, 0., 0.);
    for (i, (key, (teams, goals))) in first.iter().enumerate() {
        let Some((late, late_goals)) = last.get(key) else {
            continue;
        };
        if late
            .iter()
            .any(|team| LINES.iter().any(|&line| team.count_position(line) == 0))
        {
            continue;
        }
        n += 1;
        actual_first += f64::from(*goals);
        actual_last += f64::from(*late_goals);
        // Each pair has both real venues across the schedule. Restart the
        // same match stream in each arm. Later event paths may diverge.
        let stream = seed * goal_seeds::STREAMS_PER_WORLD + i as u64;
        let mut ranks = key.rsplit('-').take(2).map(|r| r.parse::<usize>().unwrap());
        let away_rank = ranks.next().unwrap();
        let home_favourite = ranks.next().unwrap() < away_rank;
        base.add(teams.clone(), stream, home_favourite);
        for (arm, swap) in arms.iter_mut().zip(SWAPS) {
            arm.add(inputs(teams, late, swap, i), stream, home_favourite);
        }
    }
    assert!(100 * n >= 14 * 380 * 97, "incomplete common sample {n}");
    let games = n as f64;
    let fall = (actual_first - actual_last) / games;
    println!(
        "FIRST {tag} draw={:.5} favourite_ppg_edge={:.5} conversion={:.5}",
        base.draws / games,
        base.edge / games,
        base.goals / base.on
    );
    println!("ENDPOINT {tag} games={n} actual_first={:.5} actual_last={:.5} fall={fall:.5} frozen_first={:.5} shots={:.5} on={:.5}",
        actual_first/games,actual_last/games,base.goals/games,base.shots/games,base.on/games);
    let mut singles = 0.;
    let mut joint = 0.;
    for (arm, swap) in arms.into_iter().zip(SWAPS) {
        let loss = (base.goals - arm.goals) / games;
        println!("SWAP {tag} arm={swap:?} goals={:.5} loss={loss:.5} share={:.5} shots={:.5} on={:.5} conversion={:.5} draw={:.5} favourite_ppg_edge={:.5}",
            arm.goals/games,loss/fall,arm.shots/games,arm.on/games,arm.goals/arm.on,arm.draws/games,arm.edge/games);
        match swap {
            // Apply the joint keeper difference to the earlier actual level.
            Swap::SettledKeeper => {
                let opening = actual_first / games - loss;
                let late = actual_last / games;
                println!("LEVEL_KEEPERS {tag} games={n} frozen_s{from}={:.5} frozen_s{from}_late_gk={:.5} estimated_s{from}={opening:.5} actual_s{to}={late:.5} remaining={:.5}",
                    base.goals / games, arm.goals / games, opening - late);
            }
            // Nested probes overlap with Line. Count each attribute once.
            Swap::ShotThree
            | Swap::KeeperThree
            | Swap::KeeperTraits
            | Swap::KeeperCondition
            | Swap::ForwardCondition => {}
            Swap::All => joint = loss,
            Swap::Late => {
                let interaction = joint - singles;
                let shape = loss - joint;
                let outside = fall - loss;
                println!("BALANCE {tag} singles={singles:.5} interaction={interaction:.5} shape_and_matching={shape:.5} outside_replay={outside:.5}");
            }
            _ => singles += loss,
        }
    }
}
