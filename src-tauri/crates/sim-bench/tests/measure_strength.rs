//! #1525. Reuse exported real lineups. All experiments use live minutes,
//! no touchline commands, a fresh RNG per leg and no observer draws.
use engine::{
    EventType, LiveMatchState, MatchConfig, MatchReport, PlayStyle, PlayerRole, Position, Side,
    TeamData, Zone,
};
use rand::{rngs::StdRng, SeedableRng};
use std::io::{BufRead, BufReader};

fn points(gf: u8, ga: u8) -> f64 {
    if gf > ga {
        3.
    } else {
        f64::from(gf == ga)
    }
}

/// Given a win and draw, when added, then they earn four points.
#[test]
#[ignore = "diagnostic arithmetic"]
fn a_win_and_a_draw_earn_four_points() {
    assert_eq!(points(2, 1) + points(1, 1), 4.);
}

type Fixture = ([f64; 2], TeamData, TeamData);

fn fixtures() -> Vec<Fixture> {
    let dir = std::path::PathBuf::from(
        std::env::var_os("XI_DIR").expect("run season-harness measure_strength with XI_DIR first"),
    );
    let mut rows = vec![];
    for seed in 1..=5 {
        let file = std::fs::File::open(dir.join(format!("{seed}.jsonl"))).unwrap();
        for row in BufReader::new(file).lines() {
            rows.push(serde_json::from_str(&row.unwrap()).unwrap());
        }
        assert_eq!(rows.len(), 1140 * seed);
    }
    rows
}

fn play(home: &TeamData, away: &TeamData, seed: u64) -> MatchReport {
    let mut state = LiveMatchState::new(
        home.clone(),
        away.clone(),
        MatchConfig::default(),
        vec![],
        vec![],
        false,
    );
    let mut rng = StdRng::seed_from_u64(seed);
    while !state.is_finished() {
        state.step_minute(&mut rng);
    }
    state.into_report()
}

#[derive(Clone, Copy, Debug)]
enum Lift {
    All,
    Build,
    Mid,
    Third,
    Header,
    Finish,
    Keeper,
}

// Both copies have the same headroom, even in the zero arm. Holding traits,
// roles and fitness fixed isolates attributes. Aerial and composure also enter duels.
fn twins(template: &TeamData, lift: Lift, gap: u8) -> (TeamData, TeamData) {
    let mut low = template.clone();
    low.play_style = PlayStyle::Balanced;
    low.tactics = Default::default();
    let mut high = low.clone();
    high.id.push_str("-copy");
    for (a, b) in high.players.iter_mut().zip(&mut low.players) {
        a.id.push_str("-copy");
        macro_rules! raise {
            ($active:expr; $($field:ident),+) => {{
                let delta = if matches!(lift, Lift::All) || $active { gap } else { 0 };
                $(b.$field = b.$field.min(91); a.$field = b.$field + delta;)+
            }}
        }
        let mid = matches!(lift, Lift::Mid) && a.position == Position::Midfielder;
        let build = matches!(lift, Lift::Build) && a.position == Position::Defender;
        let run = matches!(lift, Lift::Third) && a.position == Position::Forward;
        let stop = matches!(lift, Lift::Third) && a.position == Position::Defender;
        let keep = matches!(lift, Lift::Keeper) && a.position == Position::Goalkeeper;
        let finish = matches!(lift, Lift::Finish) && a.position != Position::Goalkeeper;
        raise!(mid||build;passing,vision,teamwork);
        raise!(mid;stamina);
        raise!(mid||run;dribbling);
        raise!(mid||stop;tackling);
        raise!(mid||stop||keep;positioning);
        raise!(run;pace,agility);
        raise!(build||run||finish;composure);
        raise!(stop;defending);
        raise!(matches!(lift,Lift::Header);aerial);
        raise!(finish;shooting);
        raise!(mid||finish;decisions);
        raise!(keep;handling,reflexes);
        raise!(false;strength,leadership,aggression);
        if matches!(lift, Lift::All) {
            assert!((a.overall() - b.overall() - gap as f64).abs() < 1e-10);
        }
    }
    (high, low)
}

#[derive(Default)]
struct Totals {
    w: u32,
    d: u32,
    l: u32,
    gf: u32,
    ga: u32,
    shots: u32,
    against: u32,
    // Numerator and opportunities for the side under study. Cross + clearance
    // is a lost header, not another failed attacking-third dribble.
    contests: [[u32; 2]; 7],
}

impl Totals {
    fn add(&mut self, r: &MatchReport, side: Side) {
        let (us, them) = if side == Side::Home {
            (&r.home_stats, &r.away_stats)
        } else {
            (&r.away_stats, &r.home_stats)
        };
        self.gf += us.goals as u32;
        self.ga += them.goals as u32;
        self.shots += us.shots as u32;
        self.against += them.shots as u32;
        match us.goals.cmp(&them.goals) {
            std::cmp::Ordering::Greater => self.w += 1,
            std::cmp::Ordering::Equal => self.d += 1,
            std::cmp::Ordering::Less => self.l += 1,
        }
        let mut count = |i: usize, win: bool| {
            self.contests[i][0] += u32::from(win);
            self.contests[i][1] += 1;
        };
        use EventType::*;
        let mut cross = false;
        for e in &r.events {
            let ours = e.side == side;
            let was_cross = cross;
            if cross {
                count(3, e.event_type != Clearance);
            }
            cross = ours && e.event_type == Cross;
            match e.event_type {
                PassCompleted if ours => count(usize::from(e.zone == Zone::Midfield), true),
                PassIntercepted if ours => count(0, false),
                Tackle | Interception if !ours && e.zone == Zone::Midfield => count(1, false),
                Dribble if ours => count(2, true),
                DribbleTackled if ours => count(2, false),
                Clearance if !ours && !was_cross => count(2, false),
                ShotBlocked | ShotOffTarget if ours => count(4, false),
                Goal | ShotSaved if ours => {
                    count(4, true);
                    count(5, e.event_type == Goal);
                }
                PenaltyGoal | PenaltyMiss if ours => count(6, e.event_type == PenaltyGoal),
                _ => {}
            }
        }
    }

    fn print(&self, label: &str) {
        let n = (self.w + self.d + self.l) as f64;
        println!(
            "PAIR {label} n={n} w={} d={} l={} gf={:.5} ga={:.5} ppg={:.5} shots={:.4} against={:.4}",
            self.w,self.d,self.l,self.gf as f64/n,self.ga as f64/n,
            (3*self.w+self.d) as f64/n,self.shots as f64/n,self.against as f64/n
        );
        for (name, [wins, total]) in [
            "build",
            "mid",
            "third",
            "header",
            "accuracy",
            "conversion",
            "penalty",
        ]
        .into_iter()
        .zip(self.contests)
        {
            assert!(total > 0);
            let p = wins as f64 / total as f64;
            println!(
                "OBS {label} event={name} n={total} rate={p:.5} minus_half={:.5}",
                p - 0.5
            );
        }
    }
}

fn paired(rows: &[Fixture], lift: Lift, gap: u8) {
    let (mut totals, mut opposite) = (Totals::default(), Totals::default());
    for (i, (_, xi, _)) in rows.iter().enumerate() {
        let (high, low) = twins(xi, lift, gap);
        let seed = 15250000 + i as u64;
        for (home, away, side) in [(&high, &low, Side::Home), (&low, &high, Side::Away)] {
            let report = play(home, away, seed);
            totals.add(&report, side);
            opposite.add(&report, side.opposite());
        }
    }
    if gap == 0 {
        assert_eq!(
            (totals.w, totals.gf, totals.shots),
            (totals.l, totals.ga, totals.against)
        );
        assert_eq!(totals.contests, opposite.contests);
    }
    totals.print(&format!("group={lift:?} gap={gap} side=raised"));
    opposite.print(&format!("group={lift:?} gap={gap} side=base"));
}

/// Given every home XI and its identical copy, when all attributes move together,
/// then report the live return on an exact rating gap in both venues.
#[test]
#[ignore = "release measurement for #1525"]
fn response_to_a_rating_gap() {
    let rows = fixtures();
    for gap in [0, 1, 2, 3, 5, 8] {
        paired(&rows, Lift::All, gap);
    }
}

/// Given the same pairs and streams, when only one skill family improves,
/// then separate creating shots, finishing and preventing goals.
#[test]
#[ignore = "release measurement for #1525"]
fn response_to_five_points_in_one_group() {
    let rows = fixtures();
    for lift in [
        Lift::Build,
        Lift::Mid,
        Lift::Third,
        Lift::Header,
        Lift::Finish,
        Lift::Keeper,
    ] {
        paired(&rows, lift, 5);
    }
}

/// Given actual opponents, when successive kickoff inputs are restored,
/// then report half the mirrored points margin per point of opening Club OVR.
#[test]
#[ignore = "release measurement for #1525"]
fn response_as_match_inputs_return() {
    let rows = fixtures();
    for (step, name) in [
        "raw",
        "fit",
        "condition",
        "mood",
        "traits",
        "roles",
        "style",
        "dials",
    ]
    .into_iter()
    .enumerate()
    {
        let mut by_gap = std::collections::BTreeMap::<u8, Totals>::new();
        let mut xy = 0.;
        let mut xx = 0.;
        let mut goals = 0u32;
        for (i, ([x, y], a, b)) in rows.iter().enumerate() {
            let (mut a, mut b) = (a.clone(), b.clone());
            for team in [&mut a, &mut b] {
                if step < 7 {
                    team.tactics = Default::default();
                }
                if step < 6 {
                    team.play_style = PlayStyle::Balanced;
                }
                for p in &mut team.players {
                    if step < 5 {
                        p.role = PlayerRole::Standard;
                    }
                    if step < 4 {
                        p.traits.clear();
                    }
                    if step < 3 {
                        p.morale_factor = 1.;
                    }
                    if step < 2 {
                        p.condition = 100;
                    }
                    if step < 1 {
                        p.line_familiarity = [1.; 4];
                    }
                }
            }
            let seed = 25250000 + i as u64;
            for (r, sign) in [(play(&a, &b, seed), 1.), (play(&b, &a, seed), -1.)] {
                // Real sides at equal style, dials and roles. Unlike twins they can
                // differ in shape and in every player's profile. Reuse the same reports.
                let gap = (x - y).abs().round() as u8;
                if name == "traits" && matches!(gap, 1 | 2 | 3 | 5 | 8) {
                    let favourite = if sign * (x - y) > 0. {
                        Side::Home
                    } else {
                        Side::Away
                    };
                    by_gap.entry(gap).or_default().add(&r, favourite);
                }
                let (h, v) = (r.home_goals, r.away_goals);
                goals += u32::from(h) + u32::from(v);
                xy += sign * (x - y) * (points(h, v) - points(v, h)) / 2.;
                xx += (x - y).powi(2);
            }
        }
        if name == "traits" {
            assert_eq!(by_gap.len(), 5);
            for (gap, totals) in by_gap {
                totals.print(&format!("group=ClubOVR gap={gap} side=favourite"));
            }
        }
        println!(
            "RESTORE step={name} beta={:.6} gpg={:.5}",
            xy / xx,
            goals as f64 / (2 * rows.len()) as f64
        );
    }
}

/// Given two uniform, neutral elevens before fatigue, when the ball carrier's
/// attributes rise, then compare each live rule to a coin and its own equal baseline.
/// Analytical controls for private zone_resolution rules, not event frequencies.
#[test]
#[ignore = "diagnostic arithmetic"]
fn contest_chances_before_the_first_tick() {
    let cfg = MatchConfig::default();
    let rule = |a: f64, b: f64| {
        let ratio = |x: f64, y: f64| x / (x + y);
        let accuracy = (cfg.shot_accuracy_base + (a - 50.) / 200.).clamp(0.15, 0.85);
        let conversion = (cfg.goal_conversion_base + (a - b) / 150.).clamp(0.10, 0.70);
        [
            ("build", ratio(1.3 * a, b)),
            ("retain", ratio(a, b)),
            ("mid", ratio(a, b)),
            ("third", ratio(a, b)),
            ("header", ratio(a, b)),
            ("accuracy", accuracy),
            ("conversion", conversion),
            ("goal_per_non_penalty_shot", accuracy * conversion),
            ("penalty", (0.75 + (a - b) / 300.).clamp(0.55, 0.92)),
        ]
    };
    for gap in [0, 1, 2, 3, 5, 8] {
        for ((name, p), (_, even)) in rule(70. + gap as f64, 70.).into_iter().zip(rule(70., 70.)) {
            println!(
                "RULE gap={gap} event={name} p={p:.6} minus_half={:.6} minus_even={:.6}",
                p - 0.5,
                p - even
            );
        }
    }
    assert!((rule(75., 70.)[1].1 - 15. / 29.).abs() < 1e-12);
}
