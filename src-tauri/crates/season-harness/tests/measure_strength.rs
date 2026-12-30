//! #1525. Ratings are taken before results, within each gate division.
use domain::player::Position;
use ofm_core::club_rating::{Availability, club_ovr};
use ofm_core::game::Game;
use ofm_core::live_match_manager::{MatchMode, create_live_match};
use ofm_core::player_rating::{
    effective_rating_for_assignment, positional_fit_for_assignment, team_slots_for,
};
use season_harness::divisions::divisions;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::{Scope, WorldSpec};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{BufWriter, Write};

fn slope(x: &[f64], y: &[f64]) -> f64 {
    let (a, b) = (mean(x), mean(y));
    x.iter().zip(y).map(|(u, v)| (u - a) * (v - b)).sum::<f64>()
        / x.iter().map(|u| (u - a).powi(2)).sum::<f64>()
}
fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// Given a four-point gap and a one-point return, when fitted with an intercept,
/// then the slope is per rating point, independent of either scale's origin.
#[test]
#[ignore = "diagnostic arithmetic"]
fn a_four_point_gap_buys_one_point_per_game() {
    assert_eq!(slope(&[68., 72.], &[1., 2.]), 0.25);
}

fn sd(x: &[f64]) -> f64 {
    let m = mean(x);
    (x.iter().map(|v| (v - m).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
}

#[derive(Default)]
struct Club {
    reputation: f64,
    opening: f64,
    opening_fielded: f64,
    // One equally weighted observation per start, including the managed club.
    starts: BTreeMap<&'static str, Vec<f64>>,
}

struct Season {
    seed: u64,
    clubs: HashMap<String, Club>,
    projected: HashMap<String, HashSet<String>>,
    participants: HashMap<String, HashSet<String>>,
    export: Option<BufWriter<std::fs::File>>,
}

impl Season {
    fn new(game: &Game, seed: u64) -> Self {
        let mut clubs = HashMap::new();
        for d in divisions(game)
            .into_iter()
            .filter(|d| matches!(d.nation.as_str(), "ENG" | "PT"))
        {
            for t in d.clubs {
                clubs.insert(
                    t.id.clone(),
                    Club {
                        reputation: t.reputation as f64,
                        opening: club_ovr(game, &t.id, Availability::FullStrength).unwrap(),
                        ..Club::default()
                    },
                );
            }
        }
        assert_eq!(clubs.len(), 60);
        let export = std::env::var_os("XI_DIR").map(|dir| {
            let path = std::path::PathBuf::from(dir).join(format!("{seed}.jsonl"));
            BufWriter::new(std::fs::File::create_new(path).unwrap())
        });
        Self {
            seed,
            clubs,
            projected: HashMap::new(),
            participants: HashMap::new(),
            export,
        }
    }

    // As in board_fit, observe the day that opens. The projection cannot consume the
    // fixture's RNG. Only the scratch copy gets a different legacy league slot.
    fn project(&mut self, game: &Game, opening: bool) {
        let today = game.clock.current_date.format("%Y-%m-%d").to_string();
        let mut scratch = None;
        for d in divisions(game)
            .into_iter()
            .filter(|d| matches!(d.nation.as_str(), "ENG" | "PT"))
        {
            let mut loaded = false;
            for (i, f) in d.league.fixtures.iter().enumerate() {
                let due = if opening {
                    f.matchday == 1
                } else {
                    f.date == today
                };
                if !due || !f.counts_for_league_standings() || f.result.is_some() {
                    continue;
                }
                let view = scratch.get_or_insert_with(|| game.clone());
                if !loaded {
                    view.league = Some(d.league.clone());
                    loaded = true;
                }
                let snap = create_live_match(view, i, MatchMode::Instant, false)
                    .unwrap()
                    .snapshot();
                if !opening && let Some(file) = &mut self.export {
                    let ratings =
                        [&snap.home_team, &snap.away_team].map(|t| self.clubs[&t.id].opening);
                    serde_json::to_writer(&mut *file, &(ratings, &snap.home_team, &snap.away_team))
                        .unwrap();
                    writeln!(file).unwrap();
                }
                for xi in [snap.home_team, snap.away_team] {
                    let managed = game
                        .teams
                        .iter()
                        .find(|t| t.id == xi.id && game.manager.team_id.as_ref() == Some(&t.id));
                    let slots = team_slots_for(managed, &xi.formation);
                    self.projected
                        .entry(f.id.clone())
                        .or_default()
                        .extend(xi.players.iter().map(|p| p.id.clone()));
                    assert_eq!((slots.len(), xi.players.len()), (11, 11));
                    let starts = &mut self.clubs.get_mut(&xi.id).unwrap().starts;
                    let mut record = |key, value| starts.entry(key).or_default().push(value);
                    record(
                        "full",
                        club_ovr(game, &xi.id, Availability::FullStrength).unwrap(),
                    );
                    record(
                        "available",
                        club_ovr(game, &xi.id, Availability::Today).unwrap(),
                    );
                    let mut lines: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
                    let mut fit = 0.;
                    let mut tired = 0.;
                    let mut stages = [0.; 4];
                    for (p, slot) in xi.players.iter().zip(slots) {
                        let player = game.players.iter().find(|q| q.id == p.id).unwrap();
                        fit += positional_fit_for_assignment(player, &slot);
                        tired += effective_rating_for_assignment(player, &slot);
                        // One live duel input per line (zone_resolution.rs), before traits.
                        let (line, attrs) = match slot.to_group_position() {
                            Position::Goalkeeper => {
                                ("GK", vec![p.handling, p.reflexes, p.positioning])
                            }
                            Position::Defender => (
                                "DEF",
                                vec![p.defending, p.tackling, p.positioning, p.aerial],
                            ),
                            Position::Midfielder => {
                                ("MID", vec![p.dribbling, p.passing, p.vision, p.teamwork])
                            }
                            Position::Forward => {
                                lines.entry("shot").or_default().push(
                                    (p.shooting as f64 + p.composure as f64 + p.decisions as f64)
                                        / 3.,
                                );
                                ("FWD", vec![p.dribbling, p.pace, p.agility, p.composure])
                            }
                            _ => unreachable!(),
                        };
                        let raw = attrs.iter().map(|&v| v as f64).sum::<f64>() / attrs.len() as f64;
                        lines.entry(line).or_default().push(raw);
                        let familiar = raw * p.familiarity_factor();
                        let conditioned = familiar * (0.6 + 0.004 * p.condition as f64);
                        for (sum, v) in stages.iter_mut().zip([
                            raw,
                            familiar,
                            conditioned,
                            conditioned * p.morale_factor,
                        ]) {
                            *sum += v;
                        }
                    }
                    for (key, values) in lines {
                        record(key, mean(&values));
                    }
                    for (key, value) in ["raw", "fit", "condition", "mood"].into_iter().zip(stages)
                    {
                        record(key, value / 11.);
                    }
                    record("picked", fit / 11.);
                    record("catchup", tired / 11.);
                    record("retention", xi.midfield_rating());
                }
            }
        }
    }
}

impl SeasonObserver for Season {
    fn on_stats_captured(&mut self, stats: &domain::stats::StatsState) {
        for row in &stats.player_matches {
            if self.projected.contains_key(&row.fixture_id) {
                self.participants
                    .entry(row.fixture_id.clone())
                    .or_default()
                    .insert(row.player_id.clone());
            }
        }
    }
    fn on_day_end(&mut self, game: &Game, _: u32, _: u32) {
        self.project(game, false);
    }
    fn on_before_rollover(&mut self, game: &Game, _: u32) {
        let mut tables = 0;
        for d in divisions(game)
            .into_iter()
            .filter(|d| matches!(d.nation.as_str(), "ENG" | "PT"))
        {
            let table = d.league.sorted_standings();
            assert_eq!(table.len(), 20);
            assert!(table.iter().all(|t| t.played == 38));
            // Stats include substitutes. The primary player on a substitution is the arrival.
            let mut missed = 0;
            for f in d
                .league
                .fixtures
                .iter()
                .filter(|f| f.counts_for_league_standings())
            {
                let report = f
                    .result
                    .as_ref()
                    .unwrap()
                    .report
                    .as_ref()
                    .expect("engine report");
                let mut starters = self.participants.remove(&f.id).unwrap();
                for event in report
                    .events
                    .iter()
                    .filter(|e| e.event_type == "Substitution")
                {
                    starters.remove(event.player_id.as_ref().unwrap());
                }
                assert_eq!(starters.len(), 22);
                missed += starters.difference(&self.projected[&f.id]).count();
            }
            let clubs: Vec<_> = table.iter().map(|t| &self.clubs[&t.team_id]).collect();
            let label = format!("seed={} division={}{}", self.seed, d.nation, d.tier);
            let ppg: Vec<_> = table.iter().map(|t| t.points as f64 / 38.).collect();
            let rep: Vec<_> = clubs.iter().map(|c| c.reputation).collect();
            let board: Vec<_> = clubs.iter().map(|c| c.opening).collect();
            let gpg = table.iter().map(|t| t.goals_for).sum::<u32>() as f64 / 380.;
            println!(
                "TABLE {label} missed={missed} gpg={gpg:.5} mean={:.5} champ={:.5} quarter={:.5} sd_points={:.5}",
                mean(&ppg),
                ppg[0],
                mean(&ppg[..5]),
                38. * sd(&ppg)
            );
            let report = |name: &str, x: &[f64]| {
                let beta = slope(x, &ppg);
                let best = if name == "decile" {
                    1.
                } else {
                    x.iter().copied().reduce(f64::max).unwrap()
                };
                let ties = x.iter().filter(|&&v| v == best).count();
                let title = if x[0] == best { 1. / ties as f64 } else { 0. };
                let residual: Vec<_> = x.iter().zip(&ppg).map(|(v, y)| y - beta * v).collect();
                let excess = x
                    .iter()
                    .zip(&ppg)
                    .filter(|(v, _)| **v == best)
                    .map(|(_, y)| y - mean(&ppg))
                    .sum::<f64>()
                    / ties as f64;
                println!(
                    "FIT {label} x={name} mean={:.5} sd={:.5} per100={:.5} per_ovr={:.5} beta={beta:.6} residual={:.5} gap={:.5} predicted={:.5} actual={excess:.5} title={title}",
                    mean(x),
                    sd(x),
                    100. * slope(&rep, x),
                    slope(&board, x),
                    sd(&residual) * 38.,
                    best - mean(x),
                    beta * (best - mean(x))
                );
            };
            report("rep", &rep);
            report("board", &board);
            let fielded: Vec<_> = clubs.iter().map(|c| c.opening_fielded).collect();
            report("opening_fielded", &fielded);
            let deciles: Vec<_> = fielded
                .iter()
                .map(|v| (fielded.iter().filter(|u| *u > v).count() / 2 + 1) as f64)
                .collect();
            report("decile", &deciles);
            for key in clubs[0].starts.keys() {
                let x: Vec<_> = clubs
                    .iter()
                    .map(|c| {
                        let values = &c.starts[key];
                        assert_eq!(values.len(), 38, "{label} {key}");
                        mean(values)
                    })
                    .collect();
                report(key, &x);
            }
            tables += 1;
        }
        assert_eq!(tables, 3);
        assert_eq!(self.projected.len(), 1140);
        if let Some(file) = &mut self.export {
            file.flush().unwrap();
        }
    }
}

/// Given five fully active worlds, when their first league seasons finish,
/// then relate each complete table to opening ratings and to projected match XIs.
#[test]
#[ignore = "release measurement for #1525"]
fn strength_through_the_first_season() {
    std::thread::scope(|scope| {
        for seed in 1..=5 {
            scope.spawn(move || {
                let mut game = WorldSpec::gate(seed)
                    .with_scope(Scope::Everything)
                    .build()
                    .unwrap();
                let mut season = Season::new(&game, seed);
                // Rate the first round at world creation, before any transfer or training.
                season.project(&game, true);
                for club in season.clubs.values_mut() {
                    assert_eq!(club.starts["catchup"].len(), 1);
                    club.opening_fielded = club.starts["catchup"][0];
                    club.starts.clear();
                }
                season.projected.clear();
                season.project(&game, false);
                run_seasons(&mut game, RunOptions::seasons(1), &mut season).unwrap();
            });
        }
    });
}
