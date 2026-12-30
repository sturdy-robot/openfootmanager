//! #1525. GOAL_DIR receives verified first and last kickoffs for sim-bench.
//! The career stores only a compact event log. Reproduce each match on a
//! separate day-opening copy, then reconcile it with the actual participants.
use domain::age::age_on_or_unknown;
use domain::league::{CompactMatchEvent, Fixture, MatchResult};
use domain::player::{Player, SquadRole};
use domain::stats::StatsState;
use ofm_core::club_rating::{Availability, club_ovr};
use ofm_core::end_of_season::{EndOfSeasonSummary, is_league_complete, is_season_complete};
use ofm_core::game::Game;
use ofm_core::live_match_manager::{MatchMode, kick_off_live_match};
use ofm_core::training_probe;
use season_harness::distribution::distribution_report;
use season_harness::divisions::divisions;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::{Scope, WorldSpec};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufWriter, Write};
use std::path::PathBuf;

#[path = "../../../tests/support/goal_seeds.rs"]
mod goal_seeds;

/// Given two penalty goals and eight other targets, when moving the conversion
/// estimate by one point, then only the eight ordinary targets respond.
#[test]
fn the_scoring_interval_excludes_penalties() {
    let rates = Rates {
        games: 2,
        goals: 5,
        target: 10,
        scored: 2,
        ..Default::default()
    };
    let level = rates.level();
    assert_eq!((level.goals, level.targets), (2.5, 4.));
    let (low, high) = level.interval();
    assert!((2.5 + 4. * low - 2.554736842105263).abs() < 1e-9);
    assert!((2.5 + 4. * high - 3.123202614379085).abs() < 1e-9);
}

/// Given early and late seasons farther apart than the scoring band, when
/// intersecting their ranges, then no single offset fits.
#[test]
fn a_steep_fall_rules_out_one_conversion_shift() {
    let first = Level {
        goals: 3.1,
        targets: 8.,
    };
    let last = Level {
        goals: 2.0,
        targets: 8.,
    };
    let (low, high) = common_interval([first, last]);
    assert!(low > high);
}

/// Given starters at the two cutoffs, when counting the tails, then 70 is
/// outside the low tail and 95 is inside the high one.
#[test]
fn starter_tails_include_every_start_once() {
    let mut tails = Tails::default();
    for (fitness, condition) in [(69., 80.), (70., 70.), (94., 55.), (95., 69.)] {
        tails.add(fitness, condition);
    }
    assert_eq!(
        (tails.n, tails.unfit, tails.high, tails.tired),
        (4, 1, 1, 2)
    );
}

/// Given two candidates, when the stronger starts, then pool growth and the selection premium reconcile.
#[test]
fn selection_is_measured_against_the_same_clubs_pool() {
    let mut path = KeeperPath::default();
    path.add(
        [70., 2., 0., 3., 0.],
        &[[70., 2., 0., 3., 0.], [60., 0., 1., 2., 0.]],
    );
    assert_eq!(path.pool, [65., 1., 0.5, 2.5, 0.]);
    assert_eq!(path.premium, 6.);
    assert_eq!(path.starter.iter().sum::<f64>(), 75.);
}

/// Given a won dribble and a cross cleared, when counting the attack,
/// then there is just one final-third contest and the header is lost.
#[test]
#[ignore = "measurement arithmetic"]
fn a_cleared_cross_is_not_a_second_dribble() {
    let mut flow = Funnel::default();
    for event in ["Dribble", "Cross", "Clearance"] {
        flow.record(event, false);
    }
    assert_eq!(flow.counts[2], [1, 1]);
    assert_eq!(flow.counts[3], [0, 1]);
}

/// Given two fully active shipped worlds, when ten seasons finish,
/// then trace the scoring rate through the starting players and the match events.
#[test]
#[ignore = "ten seasons and independent replay of each league fixture"]
fn where_goals_disappear_over_ten_seasons() {
    let seeds = goal_seeds::pair();
    println!(
        "GOALS ARM={} {} SEEDS={},{}",
        training_probe::ARM.name(),
        training_probe::settings(),
        seeds[0],
        seeds[1]
    );
    std::thread::scope(|scope| {
        let jobs = seeds.map(|seed| {
            scope.spawn(move || {
                let mut game = WorldSpec::shipped(seed)
                    .with_scope(Scope::Everything)
                    .build()
                    .unwrap();
                let mut trace = Trace {
                    seed,
                    ..Trace::default()
                };
                training_probe::start_goals();
                print_distribution(&game, seed, 0);
                trace.open(&game, 1);
                run_seasons(&mut game, RunOptions::seasons(10), &mut trace).unwrap();
                drop(training_probe::finish_season());
                println!("GOALS_DONE seed={seed}");
                trace.levels
            })
        });
        let levels = jobs.map(|job| job.join().unwrap());
        let (low, high) = common_interval(levels.into_iter().flatten());
        let means = std::array::from_fn::<_, 10, _>(|year| Level {
            goals: (levels[0][year].goals + levels[1][year].goals) / 2.,
            targets: (levels[0][year].targets + levels[1][year].targets) / 2.,
        });
        for (year, mean) in means.iter().enumerate() {
            println!(
                "LEVEL_MEAN S{} common_goals={:.5} np_on={:.5}",
                year + 1,
                mean.goals,
                mean.targets
            );
        }
        println!(
            "LEVEL_RANGE scope=individual seasons=10 seeds=2 delta_low={low:.6} delta_high={high:.6} overlap={}",
            low <= high
        );
        let (low, high) = common_interval(means);
        println!(
            "LEVEL_RANGE scope=means seasons=10 seeds=2 delta_low={low:.6} delta_high={high:.6} overlap={}",
            low <= high
        );
    });
}

fn print_distribution(game: &Game, seed: u64, season: u32) {
    let d = distribution_report(game);
    println!(
        "BAND seed={seed} S{season} players={} seniors={} S={:.8} A={:.8} wonderkids={:.8}",
        d.players, d.seniors, d.senior_ovr_s_share, d.senior_ovr_a_share, d.wonderkid_share
    );
}

#[derive(Default, Clone, Copy)]
struct Level {
    goals: f64,
    targets: f64,
}

impl Level {
    // Linear sensitivity only. Freeze non-penalty shots on target, ignore
    // clamps and tactical multipliers. A later change still needs a real run.
    fn interval(self) -> (f64, f64) {
        static BAND: std::sync::LazyLock<(f64, f64)> = std::sync::LazyLock::new(|| {
            let artifact: serde_json::Value =
                serde_json::from_str(include_str!("../../sim-bench/data/big5-scorelines.json"))
                    .unwrap();
            let goals = artifact["metrics"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["key"] == "goals_per_game")
                .unwrap();
            (
                goals["low"].as_f64().unwrap(),
                goals["high"].as_f64().unwrap(),
            )
        });
        assert!(self.targets > 0.);
        (
            (BAND.0 - self.goals) / self.targets,
            (BAND.1 - self.goals) / self.targets,
        )
    }
}

fn common_interval(levels: impl IntoIterator<Item = Level>) -> (f64, f64) {
    levels
        .into_iter()
        .map(Level::interval)
        .fold((f64::NEG_INFINITY, f64::INFINITY), |(lo, hi), (a, b)| {
            (lo.max(a), hi.min(b))
        })
}

const FIELDS: [&str; 26] = [
    "pace",
    "stamina",
    "strength",
    "agility",
    "passing",
    "shooting",
    "tackling",
    "dribbling",
    "defending",
    "positioning",
    "vision",
    "decisions",
    "composure",
    "aggression",
    "teamwork",
    "leadership",
    "handling",
    "reflexes",
    "aerial",
    "ovr",
    "age",
    "condition",
    "morale",
    "fitness",
    "fit",
    "traits",
];
type Values = [f64; FIELDS.len()];

fn values(p: &Player, age: i32, fit: f64) -> Values {
    // turn/squad.rs::to_engine_player copies the 19 raw values unchanged.
    let a = &p.attributes;
    let raw = [
        a.pace,
        a.stamina,
        a.strength,
        a.agility,
        a.passing,
        a.shooting,
        a.tackling,
        a.dribbling,
        a.defending,
        a.positioning,
        a.vision,
        a.decisions,
        a.composure,
        a.aggression,
        a.teamwork,
        a.leadership,
        a.handling,
        a.reflexes,
        a.aerial,
        p.ovr,
        0,
        p.condition,
        p.morale,
        p.fitness,
        0,
        0,
    ];
    let mut v = raw.map(f64::from);
    v[20] = f64::from(age);
    v[24] = fit;
    v[25] = p.traits.len() as f64;
    v
}

#[derive(Default)]
struct Means {
    n: usize,
    sum: Values,
}

impl Means {
    fn add(&mut self, v: Values) {
        self.n += 1;
        for (s, x) in self.sum.iter_mut().zip(v) {
            *s += x;
        }
    }
    fn mean(&self) -> Values {
        self.sum.map(|v| v / self.n as f64)
    }
    fn print(&self, label: &str) {
        let fields = FIELDS
            .iter()
            .zip(self.mean())
            .map(|(k, x)| format!("{k}={x:.3}"))
            .collect::<Vec<_>>()
            .join(" ");
        println!("{label} n={} {fields}", self.n);
    }
}

#[derive(Default)]
struct Funnel {
    // Successes and attempts. A clearance immediately following a cross
    // resolves the header. A tackle paired with DribbleTackled counts once.
    counts: [[u64; 2]; 4],
    cross: bool,
}
impl Funnel {
    fn record(&mut self, event: &str, mid: bool) {
        let header = self.cross;
        if header {
            self.contest(3, event != "Clearance");
        }
        self.cross = event == "Cross";
        match event {
            "PassCompleted" => self.contest(usize::from(mid), true),
            "PassIntercepted" => self.contest(0, false),
            "Tackle" | "Interception" if mid => self.contest(1, false),
            "Dribble" => self.contest(2, true),
            "DribbleTackled" => self.contest(2, false),
            "Clearance" if !header => self.contest(2, false),
            _ => {}
        }
    }
    fn contest(&mut self, i: usize, won: bool) {
        self.counts[i][0] += u64::from(won);
        self.counts[i][1] += 1;
    }
}

// At actual kickoff: first observation, training, loans, aging, other refreshes.
type Sources = [f64; 5];

#[derive(Default)]
struct KeeperPath {
    n: usize,
    candidates: usize,
    starter: Sources,
    pool: Sources,
    premium: f64,
}

impl KeeperPath {
    fn add(&mut self, chosen: Sources, pool: &[Sources]) {
        if pool.is_empty() {
            return;
        }
        self.n += 1;
        self.candidates += pool.len();
        for (i, value) in chosen.into_iter().enumerate() {
            let mean = pool.iter().map(|p| p[i]).sum::<f64>() / pool.len() as f64;
            self.starter[i] += value;
            self.pool[i] += mean;
            self.premium += value - mean;
        }
    }

    fn print(&self, tag: &str) {
        let n = self.n as f64;
        for (group, values) in [("chosen", self.starter), ("pool", self.pool)] {
            let [entry, train, loan, rollover, residual] = values.map(|x| x / n);
            println!(
                "GK_PATH {tag} group={group} n={} candidates={:.3} entry={entry:.3} training={train:.3} loans={loan:.3} rollover={rollover:.3} residual={residual:.3} premium={:.3}",
                self.n,
                self.candidates as f64 / n,
                self.premium / n
            );
        }
    }
}

struct Start {
    id: String,
    line: String,
    values: Values,
}
type Key = (String, String);
struct Replay {
    starters: Vec<Start>,
    mix: Vec<String>,
    teams: Vec<u8>,
    flow: Funnel,
    score: [u64; 3],
    shots: [[u16; 2]; 2],
    events: Vec<CompactMatchEvent>,
}

fn replay(game: &mut Game, index: usize, export: bool) -> Result<Replay, String> {
    let mut session = kick_off_live_match(game, index, MatchMode::Instant, false)?;
    let snap = session.snapshot();
    let mut starters = Vec::new();
    let mut mix = Vec::new();
    let today = game.clock.current_date.date_naive();
    for team in [&snap.home_team, &snap.away_team] {
        mix.push(format!("style={:?}", team.play_style));
        mix.push(format!("formation={}", team.formation));
        for dial in team.tactics.dials() {
            mix.push(format!("dial={dial:?}"));
        }
        for p in &team.players {
            let original = game.players.iter().find(|q| q.id == p.id).unwrap();
            let age = age_on_or_unknown(today, &original.date_of_birth);
            starters.push(Start {
                id: p.id.clone(),
                line: format!("{:?}", p.position),
                values: values(original, age, p.familiarity_factor()),
            });
        }
    }
    let teams = if export {
        serde_json::to_vec(&(&snap.home_team, &snap.away_team)).unwrap()
    } else {
        vec![]
    };
    session.run_to_completion();
    let report = session.match_state.into_report();
    let mut flow = Funnel::default();
    let mut events = Vec::new();
    for e in &report.events {
        let name = format!("{:?}", e.event_type);
        flow.record(&name, format!("{:?}", e.zone) == "Midfield");
        // Only these events survive turn/post_match.rs::compact_match_report.
        if matches!(
            name.as_str(),
            "Goal"
                | "PenaltyGoal"
                | "PenaltyMiss"
                | "YellowCard"
                | "RedCard"
                | "SecondYellow"
                | "Injury"
                | "Substitution"
        ) {
            events.push(CompactMatchEvent {
                minute: e.minute,
                event_type: name,
                side: format!("{:?}", e.side),
                player_id: e.player_id.clone(),
                secondary_player_id: e.secondary_player_id.clone(),
            });
        }
    }
    let shots = [&report.home_stats, &report.away_stats].map(|s| [s.shots, s.shots_on_target]);
    let score = [
        u64::from(report.home_goals),
        u64::from(report.away_goals),
        u64::from(report.total_minutes),
    ];
    Ok(Replay {
        starters,
        mix,
        teams,
        flow,
        score,
        shots,
        events,
    })
}

#[derive(Default)]
struct Tails {
    n: usize,
    unfit: usize,
    high: usize,
    tired: usize,
}

impl Tails {
    fn add(&mut self, fitness: f64, condition: f64) {
        self.n += 1;
        self.unfit += usize::from(fitness < 70.);
        self.high += usize::from(fitness >= 95.);
        self.tired += usize::from(condition < 70.);
    }
}

#[derive(Default)]
struct Rates {
    tails: BTreeMap<String, Tails>,
    keepers: KeeperPath,
    games: u64,
    goals: u64,
    shots: u64,
    target: u64,
    penalties: u64,
    scored: u64,
    verified: u64,
    verified_goals: u64,
    flow: Funnel,
    players: BTreeMap<(String, &'static str), Means>,
    mix: BTreeMap<String, usize>,
}
impl Rates {
    fn level(&self) -> Level {
        Level {
            goals: self.goals as f64 / self.games as f64,
            targets: (self.target - self.scored) as f64 / self.games as f64,
        }
    }

    // Change one factor at a time in order down the funnel. Use the complete
    // fixture results, including games excluded from the XI comparisons.
    fn account(&self, first: &Self, tag: &str) {
        let stages = |r: &Self| {
            let shots = (r.shots - r.penalties) as f64;
            let on = (r.target - r.scored) as f64;
            (
                shots / r.games as f64,
                on / shots,
                (r.goals - r.scored) as f64 / on,
                r.scored as f64 / r.games as f64,
            )
        };
        let (s, a, c, p) = stages(first);
        let (t, b, d, q) = stages(self);
        let loss = [(s - t) * a * c, t * (a - b) * c, t * b * (c - d), p - q];
        let total = first.goals as f64 / first.games as f64 - self.goals as f64 / self.games as f64;
        assert!((loss.iter().sum::<f64>() - total).abs() < 1e-9);
        println!(
            "LOST {tag} games={} volume={:.5} accuracy={:.5} conversion={:.5} penalties={:.5} total={total:.5}",
            self.games, loss[0], loss[1], loss[2], loss[3]
        );
    }

    fn result(&mut self, score: &MatchResult) {
        let report = score.report.as_ref().expect("engine fixture");
        self.games += 1;
        self.goals += u64::from(score.home_goals) + u64::from(score.away_goals);
        for stats in [&report.home_stats, &report.away_stats] {
            self.shots += u64::from(stats.shots);
            self.target += u64::from(stats.shots_on_target);
        }
        for event in &report.events {
            match event.event_type.as_str() {
                "PenaltyGoal" => {
                    self.penalties += 1;
                    self.scored += 1;
                }
                "PenaltyMiss" => self.penalties += 1,
                _ => {}
            }
        }
    }

    fn add(
        &mut self,
        score: &MatchResult,
        projected: Option<Replay>,
        mut participants: HashSet<String>,
        origins: &HashMap<String, &'static str>,
    ) -> Option<Vec<u8>> {
        let report = score.report.as_ref().expect("engine fixture");
        let shots = [&report.home_stats, &report.away_stats].map(|s| [s.shots, s.shots_on_target]);
        let goals = u64::from(score.home_goals) + u64::from(score.away_goals);
        self.result(score);
        for event in &report.events {
            if event.event_type == "Substitution" {
                participants.remove(event.player_id.as_ref().unwrap());
            }
        }
        let p = projected?;
        if participants.len() != 22
            || p.starters.len() != 22
            || !p.starters.iter().all(|s| participants.contains(&s.id))
            || p.events != report.events
            || p.shots != shots
            || p.score
                != [
                    u64::from(score.home_goals),
                    u64::from(score.away_goals),
                    u64::from(report.total_minutes),
                ]
        {
            return None;
        }
        self.verified += 1;
        self.verified_goals += goals;
        for (total, game) in self.flow.counts.iter_mut().zip(p.flow.counts) {
            total[0] += game[0];
            total[1] += game[1];
        }
        for key in p.mix {
            *self.mix.entry(key).or_default() += 1;
        }
        for start in p.starters {
            let origin = origins.get(&start.id).copied().unwrap_or("other");
            self.tails
                .entry(start.line.clone())
                .or_default()
                .add(start.values[23], start.values[21]);
            for group in ["all", origin] {
                self.players
                    .entry((start.line.clone(), group))
                    .or_default()
                    .add(start.values);
            }
        }
        Some(p.teams)
    }

    fn print(&self, tag: &str) {
        let rate = |x: u64, n: u64| x as f64 / n as f64;
        let per = |x| rate(x, self.games);
        let mut stages = String::new();
        for (name, [won, total]) in ["build", "mid", "third", "header"]
            .into_iter()
            .zip(self.flow.counts)
        {
            stages.push_str(&format!(
                " {name}={:.5} {name}_success={:.5}",
                rate(total, self.verified),
                rate(won, total)
            ));
        }
        println!(
            "FUNNEL {tag} games={} verified={} goals={:.5} verified_goals={:.5}{stages} shots={:.5} on={:.5} accuracy={:.5} goals_per_on={:.5} goals_per_shot={:.5} penalties={:.5} pen_goals={:.5} np_accuracy={:.5} np_conversion={:.5}",
            self.games,
            self.verified,
            per(self.goals),
            rate(self.verified_goals, self.verified),
            per(self.shots),
            per(self.target),
            rate(self.target, self.shots),
            rate(self.goals, self.target),
            rate(self.goals, self.shots),
            per(self.penalties),
            per(self.scored),
            rate(self.target - self.scored, self.shots - self.penalties),
            rate(self.goals - self.scored, self.target - self.scored)
        );
        self.keepers.print(tag);
        for (line, tails) in &self.tails {
            let fraction = |count: usize| count as f64 / tails.n as f64;
            println!(
                "TAILS {tag} line={line} n={} fitness_lt70={:.5} fitness_ge95={:.5} condition_lt70={:.5}",
                tails.n,
                fraction(tails.unfit),
                fraction(tails.high),
                fraction(tails.tired)
            );
        }
        assert!(
            self.keepers.n as u64 * 100 >= 99 * 2 * self.games,
            "keeper coverage {tag}"
        );
        for ((line, origin), row) in &self.players {
            row.print(&format!("START {tag} line={line} origin={origin}"));
        }
        for (key, n) in &self.mix {
            println!(
                "MIX {tag} {key} n={n} share={:.5}",
                rate(*n as u64, 2 * self.verified)
            );
        }
        assert!(
            self.games > 0 && self.verified * 100 >= 99 * self.games,
            "check coverage {tag}"
        );
    }
}

#[derive(Default)]
struct Trace {
    levels: [Level; 10],
    seed: u64,
    start_date: String,
    origins: HashMap<String, &'static str>,
    generated: HashMap<(String, u8), Means>,
    last: HashMap<String, Values>,
    rank: HashMap<String, usize>,
    copies: HashMap<Key, Replay>,
    played: HashMap<Key, HashSet<String>>,
    first: Rates,
}

fn key(f: &Fixture) -> Key {
    (f.id.clone(), f.home_team_id.clone())
}

impl Trace {
    fn open(&mut self, game: &Game, year: u32) {
        self.start_date = game.clock.current_date.format("%Y-%m-%d").to_string();
        self.cohort(game, year, true);
        for division in divisions(game) {
            if division.tier != 1 || !matches!(year, 1 | 10) {
                continue;
            }
            let mut clubs: Vec<_> = division
                .clubs
                .iter()
                .map(|t| {
                    (
                        club_ovr(game, &t.id, Availability::FullStrength).unwrap(),
                        t.id.clone(),
                    )
                })
                .collect();
            clubs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            for (rank, (_, id)) in clubs.into_iter().enumerate() {
                self.rank.insert(id, rank);
            }
        }
        training_probe::replay_without_capture(|| self.project(game, year));
    }

    // Within the same surviving players, separate changes during play from
    // changes at rollover. Neither is inferred from changing starter averages.
    fn cohort(&mut self, game: &Game, year: u32, opening: bool) {
        let mut changes: BTreeMap<_, Means> = BTreeMap::new();
        let mut grown: BTreeMap<_, Means> = BTreeMap::new();
        let mut eligible = 0;
        for p in game.players.iter().filter(|p| !p.retired) {
            training_probe::observe_entry(p);
            let age = age_on_or_unknown(game.clock.current_date.date_naive(), &p.date_of_birth);
            let pos = format!("{:?}", p.natural_position);
            let line = format!("{:?}", p.natural_position.to_group_position());
            let v = values(p, age, 1.);
            let origin = *self
                .origins
                .entry(p.id.clone())
                .or_insert(if year == 1 && opening {
                    "initial"
                } else if p.squad_role == SquadRole::Youth {
                    "academy"
                } else {
                    "other"
                });
            if let Some(prev) = self.last.insert(p.id.clone(), v) {
                let band = match prev[20] as i32 {
                    ..=21 => "young",
                    22..=26 => "prime",
                    _ => "older",
                };
                changes
                    .entry((line, band))
                    .or_default()
                    .add(std::array::from_fn(|i| v[i] - prev[i]));
            }
            if !opening || age != 27 || origin != "initial" {
                continue;
            }
            let cell = (pos.clone(), p.ovr);
            if year == 1 {
                self.generated.entry(cell).or_default().add(v);
            } else if year == 10 {
                eligible += 1;
                if let Some(reference) = self.generated.get(&cell) {
                    let base = reference.mean();
                    grown
                        .entry(pos)
                        .or_default()
                        .add(std::array::from_fn(|i| v[i] - base[i]));
                }
            }
        }
        let seed = self.seed;
        let phase = if opening { "rollover" } else { "in_season" };
        for ((line, band), row) in changes {
            row.print(&format!(
                "DELTA seed={seed} S{year} phase={phase} natural={line} age_band={band}"
            ));
        }
        if year == 10 && opening {
            let matched: usize = grown.values().map(|r| r.n).sum();
            println!("AGE27 seed={seed} eligible={eligible} matched={matched}");
            for (pos, row) in grown {
                row.print(&format!("GROWN_MINUS_GENERATED seed={seed} pos={pos}"));
            }
        }
    }

    fn project(&mut self, game: &Game, year: u32) {
        let today = game.clock.current_date.format("%Y-%m-%d").to_string();
        let mut scratch = None;
        for d in divisions(game) {
            let mut loaded = false;
            for (index, f) in d.league.fixtures.iter().enumerate() {
                if f.date != today || f.result.is_some() || !f.counts_for_league_standings() {
                    continue;
                }
                let copy = scratch.get_or_insert_with(|| game.clone());
                if !loaded {
                    copy.league = Some(d.league.clone());
                    loaded = true;
                }
                let export = d.tier == 1 && matches!(year, 1 | 10);
                if let Ok(row) = replay(copy, index, export) {
                    self.copies.insert(key(f), row);
                }
            }
        }
    }
}

impl SeasonObserver for Trace {
    fn on_day_end(&mut self, game: &Game, season: u32, _day: u32) {
        if !is_season_complete(game) {
            training_probe::replay_without_capture(|| self.project(game, season));
        }
    }

    fn on_stats_captured(&mut self, stats: &StatsState) {
        for p in &stats.player_matches {
            self.played
                .entry((p.fixture_id.clone(), p.home_team_id.clone()))
                .or_default()
                .insert(p.player_id.clone());
        }
    }

    fn on_before_rollover(&mut self, game: &Game, season: u32) {
        let seed = self.seed;
        for (line, row) in ["GK", "D", "M", "F"]
            .into_iter()
            .zip(training_probe::take_wear())
        {
            println!(
                "WEAR seed={seed} S{season} natural={line} club_minutes={} club_injuries={} hits_per_1000h={:.3} club_fitness_gain={} injured_ticks={} fitness_lost={} youth_signed={}",
                row.minutes,
                row.injuries,
                60000. * row.injuries as f64 / row.minutes as f64,
                row.gained,
                row.injured_ticks,
                row.lost,
                row.recruits
            );
        }
        let mut out = matches!(season, 1 | 10).then(|| {
            let dir = PathBuf::from(
                std::env::var_os("GOAL_DIR").expect("set GOAL_DIR to a fresh directory"),
            );
            BufWriter::new(
                std::fs::File::create_new(dir.join(format!("{seed}-{season}.jsonl"))).unwrap(),
            )
        });
        let mut tiers: BTreeMap<u32, Rates> = BTreeMap::new();
        let mut keepers = training_probe::take_keepers();
        let mut common = Rates::default();
        for d in divisions(game) {
            if !is_league_complete(d.league)
                || d.league
                    .fixtures
                    .iter()
                    .any(|f| f.counts_for_league_standings() && f.date < self.start_date)
            {
                println!(
                    "EXCLUDED seed={seed} S{season} nation={} tier={}",
                    d.nation, d.tier
                );
                continue;
            }
            let rates = tiers.entry(d.tier).or_default();
            for f in d
                .league
                .fixtures
                .iter()
                .filter(|f| f.counts_for_league_standings())
            {
                let k = key(f);
                for team in [&f.home_team_id, &f.away_team_id] {
                    if let Some(choice) = keepers.remove(&(f.id.clone(), team.clone())) {
                        rates.keepers.add(choice.starter, &choice.pool);
                    }
                }
                let result = f.result.as_ref().unwrap();
                if d.tier == 1 && !matches!(d.nation.as_str(), "BR" | "AR") {
                    common.result(result);
                }
                let teams = rates.add(
                    result,
                    self.copies.remove(&k),
                    self.played.remove(&k).unwrap_or_default(),
                    &self.origins,
                );
                if d.tier == 1
                    && let (Some(file), Some(bytes)) = (&mut out, teams)
                {
                    let home = self.rank[&f.home_team_id];
                    let away = self.rank[&f.away_team_id];
                    write!(file, "[\"{}-{home}-{away}\",", d.nation).unwrap();
                    file.write_all(&bytes).unwrap();
                    writeln!(
                        file,
                        ",{}]",
                        u16::from(result.home_goals) + u16::from(result.away_goals)
                    )
                    .unwrap();
                }
            }
        }
        if let Some(file) = &mut out {
            file.flush().unwrap();
        }
        assert_eq!(common.games, 14 * 380);
        let level = common.level();
        let (low, high) = level.interval();
        self.levels[season as usize - 1] = level;
        println!(
            "LEVEL seed={seed} S{season} games={} goals={:.5} np_on={:.5} delta_low={low:.6} delta_high={high:.6}",
            common.games, level.goals, level.targets
        );
        if season == 1 {
            self.first = common;
        } else {
            common.account(&self.first, &format!("seed={seed} S{season}"));
        }
        for (tier, rates) in tiers {
            rates.print(&format!("seed={seed} S{season} tier={tier}"));
        }
        self.copies.clear();
        self.played.clear();
        self.cohort(game, season, false);
    }

    fn on_season_end(&mut self, game: &Game, _summary: &EndOfSeasonSummary, season: u32) {
        print_distribution(game, self.seed, season);
        if season < 10 {
            self.open(game, season + 1);
        }
    }
}
