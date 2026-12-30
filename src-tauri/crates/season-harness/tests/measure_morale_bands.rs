//! Research only. Cut points are the first whole number of each successive band.
//! Run in release with --test measure_morale_bands -- --ignored --nocapture.

use domain::player::SquadRole;
use domain::stats::StatsState;
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::Game;
use ofm_core::player_events::apply_player_response;
use ofm_core::slices::squad::query_squad;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::worlds::WorldSpec;
use std::collections::{BTreeMap, HashMap, HashSet};

const PROPOSAL: &[u8] = &[30, 40, 61, 80];
const SCALES: &[(&str, &[u8])] = &[
    ("home", &[41, 80]),
    ("report_counts", &[40, 80]),
    ("talk_bars/training", &[40, 70]),
    ("report_mean", &[45, 60, 75]),
    ("event_gates", &[30, 50, 90]),
    ("renewal_pressure", &[41, 61]),
    ("wage", &[51]),
    ("loan", &[56]),
    ("move_openness", &[46, 61]),
    ("proposal", PROPOSAL),
];
const REPLIES: &[(&str, &str)] = &[
    ("morale_talk_", "encourage"),
    ("bench_complaint_", "explain"),
    ("happy_player_", "praise_back"),
    ("contract_concern_", "reassure"),
];

fn percentiles<T: Copy>(sorted: &[T]) -> [T; 9] {
    [0, 5, 10, 25, 50, 75, 90, 95, 100].map(|p| sorted[(sorted.len() - 1) * p / 100])
}

fn spread(group: &str, mut values: Vec<u8>) {
    values.sort_unstable();
    let n = values.len();
    assert!(n > 0 && values[n - 1] <= 100);
    let mut histogram = [0usize; 101];
    for &value in &values {
        histogram[usize::from(value)] += 1;
    }
    print!(
        "  {group} n={n} mean={:.2} p={:?}",
        values.iter().map(|&v| f64::from(v)).sum::<f64>() / n as f64,
        percentiles(&values)
    );
    for &(name, cuts) in SCALES {
        let mut start = 0;
        let shares = cuts
            .iter()
            .copied()
            .chain([101])
            .map(|end| {
                let count = histogram[start..usize::from(end)].iter().sum::<usize>();
                start = usize::from(end);
                format!("{:.2}", 100.0 * count as f64 / n as f64)
            })
            .collect::<Vec<_>>();
        print!(" {name}={}", shares.join("/"));
    }
    println!(" counts[0..100]={histogram:?}");
}

fn snapshot(game: &Game, season: u32, day: &str) {
    let club = game.manager.team_id.as_deref().unwrap();
    let squad = query_squad(game, club).unwrap();
    println!(
        "S{season} {day} clock={} club={club}",
        game.clock.current_date.date_naive()
    );
    spread("all", game.players.iter().map(|p| p.morale).collect());
    spread("club", squad.iter().map(|row| row.player.morale).collect());
    spread(
        "first_team",
        squad
            .iter()
            .filter(|row| row.player.squad_role == SquadRole::Senior || row.match_day_eligible)
            .map(|row| row.player.morale)
            .collect(),
    );
}

#[derive(Default)]
struct Movement {
    deltas: Vec<i16>,
    crossings: usize,
}

impl Movement {
    fn record(&mut self, before: u8, after: u8) {
        let band = |v| PROPOSAL.partition_point(|&cut| cut <= v);
        self.crossings += usize::from(band(before) != band(after));
        self.deltas.push(i16::from(after) - i16::from(before));
    }

    fn report(&mut self, group: &str) {
        let n = self.deltas.len();
        if n == 0 {
            println!("  {group} n=0");
            return;
        }
        self.deltas.sort_unstable();
        let mean = self.deltas.iter().map(|&v| f64::from(v)).sum::<f64>() / n as f64;
        println!(
            "  {group} n={n} change={mean:+.2} p={:?} crossed={:.2}%",
            percentiles(&self.deltas),
            100.0 * self.crossings as f64 / n as f64
        );
    }
}

/// Where each club finished its league, for the leagues of eight clubs or more.
fn finishes(game: &Game) -> HashMap<String, &'static str> {
    let mut finishes = HashMap::new();
    for league in game.competitions.iter().filter(|l| l.standings.len() >= 8) {
        let mut table: Vec<_> = league.standings.iter().collect();
        if table.iter().all(|row| row.played == 0) {
            continue;
        }
        table.sort_by_key(|row| {
            let goals = i64::from(row.goals_for) - i64::from(row.goals_against);
            std::cmp::Reverse((row.points, goals, row.goals_for))
        });
        let clubs = table.len();
        for (place, row) in table.into_iter().enumerate() {
            let group = match place {
                0 => "1_champion",
                _ if place + 1 == clubs => "5_last",
                _ if place * 3 < clubs => "2_top_third",
                _ if place * 3 < clubs * 2 => "3_middle",
                _ => "4_bottom_third",
            };
            finishes.entry(row.team_id.clone()).or_insert(group);
        }
    }
    finishes
}

/// Seniors' morale by where their club of today finished.
fn by_finish(game: &Game, finishes: &HashMap<String, &'static str>, label: &str) {
    let mut groups: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
    let (mut issues, mut low_with_issue, mut seniors) = (0, 0, 0);
    for p in game
        .players
        .iter()
        .filter(|p| p.squad_role == SquadRole::Senior)
    {
        let Some(club) = &p.team_id else { continue };
        seniors += 1;
        if p.morale_core.unresolved_issue.is_some() {
            issues += 1;
            low_with_issue += usize::from(p.morale < 30);
        }
        if let Some(group) = finishes.get(club) {
            groups.entry(group).or_default().push(p.morale);
        }
    }
    println!("FINISH {label} seniors={seniors} issues={issues} of_them_below_30={low_with_issue}");
    for (group, mut values) in groups {
        values.sort_unstable();
        let mean = values.iter().map(|&v| f64::from(v)).sum::<f64>() / values.len() as f64;
        println!(
            "  finish {group} n={} mean={mean:.2} p={:?}",
            values.len(),
            percentiles(&values)
        );
    }
}

#[derive(Default)]
struct Diary {
    finishes: HashMap<String, &'static str>,
    // Healthy seniors at the start of the day. An unused sub counts as left out.
    before: HashMap<String, (String, u8)>,
    results: HashMap<String, &'static str>,
    played: HashSet<String>,
    talks: usize,
    changes: BTreeMap<String, Movement>,
}

impl Diary {
    fn remember(&mut self, game: &Game) {
        self.before.clear();
        for p in &game.players {
            if p.squad_role == SquadRole::Senior
                && p.injury.is_none()
                && let Some(team) = &p.team_id
            {
                self.before.insert(p.id.clone(), (team.clone(), p.morale));
            }
        }
    }

    fn matches(&mut self, game: &Game) {
        for p in &game.players {
            let Some((team, old)) = self.before.get(&p.id) else {
                continue;
            };
            let Some(outcome) = self.results.get(team) else {
                continue;
            };
            if p.team_id.as_ref() != Some(team) {
                continue;
            }
            let role = if self.played.contains(&p.id) {
                "played"
            } else {
                "left_out"
            };
            for scope in ["all", "club"] {
                if scope == "all" || game.manager.team_id.as_ref() == Some(team) {
                    self.changes
                        .entry(format!("{scope}/{outcome}/{role}"))
                        .or_default()
                        .record(*old, p.morale);
                }
            }
        }
    }

    fn conversations(&mut self, game: &Game) {
        // The day has advanced. Answer each newly delivered message once on an
        // independent copy so a reply never alters tomorrow's baseline.
        let yesterday = game
            .clock
            .current_date
            .date_naive()
            .pred_opt()
            .unwrap()
            .to_string();
        for msg in game.messages.iter().filter(|m| m.date == yesterday) {
            let Some(&(_, reply)) = REPLIES
                .iter()
                .find(|(prefix, _)| msg.id.starts_with(*prefix))
            else {
                continue;
            };
            let id = msg.context.player_id.as_ref().unwrap();
            let Some(index) = game.players.iter().position(|p| &p.id == id) else {
                continue;
            };
            let mut copy = game.clone();
            apply_player_response(&mut copy, &msg.id, "respond", reply).expect("valid inbox reply");
            self.talks += 1;
            self.changes
                .entry(format!("talk/{reply}"))
                .or_default()
                .record(game.players[index].morale, copy.players[index].morale);
        }
    }
}

impl SeasonObserver for Diary {
    fn on_season_end(&mut self, game: &Game, _: &EndOfSeasonSummary, season: u32) {
        if matches!(season, 2 | 4) {
            self.remember(game);
        }
    }

    fn on_stats_captured(&mut self, stats: &StatsState) {
        for row in &stats.team_matches {
            let outcome = match row.goals_for.cmp(&row.goals_against) {
                std::cmp::Ordering::Greater => "win",
                std::cmp::Ordering::Less => "defeat",
                std::cmp::Ordering::Equal => "draw",
            };
            // A double fixture cannot be attributed from one pair of daily readings.
            self.results
                .entry(row.team_id.clone())
                .and_modify(|r| *r = "multiple")
                .or_insert(outcome);
        }
        self.played
            .extend(stats.player_matches.iter().map(|row| row.player_id.clone()));
    }

    fn on_day_end(&mut self, game: &Game, season: u32, day: u32) {
        if season > 1 && matches!(day, 1 | 60) {
            by_finish(
                game,
                &self.finishes,
                &format!("S{season} day={day} by last season's place"),
            );
        }
        if matches!(season, 1 | 3 | 5) {
            if matches!(day, 1 | 60 | 150 | 240) {
                snapshot(game, season, &format!("day={day}"));
            }
            if !self.results.is_empty() {
                self.matches(game);
            }
            self.conversations(game);
            self.remember(game);
        }
        self.results.clear();
        self.played.clear();
    }

    fn on_before_rollover(&mut self, game: &Game, season: u32) {
        self.finishes = finishes(game);
        by_finish(
            game,
            &self.finishes,
            &format!("S{season} close by this season's place"),
        );
        if matches!(season, 1 | 3 | 5) {
            snapshot(game, season, "close");
            assert!(
                self.changes.keys().any(|key| key.starts_with("club/")),
                "no club matches"
            );
            for scope in ["all", "club"] {
                for outcome in ["win", "defeat", "draw"] {
                    for role in ["played", "left_out"] {
                        self.changes
                            .entry(format!("{scope}/{outcome}/{role}"))
                            .or_default();
                    }
                }
            }
            for (_, reply) in REPLIES {
                self.changes.entry(format!("talk/{reply}")).or_default();
            }
            for (group, mut movement) in std::mem::take(&mut self.changes) {
                movement.report(&group);
            }
        }
        self.before.clear();
    }
}

/// Given the shipped career, when five seasons pass, then report morale and
/// paired player changes in the opening, middle and final seasons.
#[test]
#[ignore = "cloud measurement in release mode"]
fn morale_in_five_seasons() {
    let seed = std::env::var("MORALE_SEED").map_or(1, |value| value.parse().unwrap());
    let mut game = WorldSpec::shipped(seed).build().unwrap();
    println!(
        "seed={} p=0/5/10/25/50/75/90/95/100 shares in % ascending {SCALES:?}",
        game.seed
    );
    let mut diary = Diary::default();
    diary.remember(&game);
    run_seasons(&mut game, RunOptions::seasons(5), &mut diary).unwrap();
    assert!(diary.talks > 0, "no inbox conversations observed");
}
