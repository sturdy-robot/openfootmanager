//! Throwaway measurement of #806 (every club match played), before and after. Never merged.
//! SEED=1 SEASONS=3 cargo test --release -p season-harness --test zz_measure_1680 -- --ignored --nocapture
//! Lines "D ..." must repeat from run to run; lines "T ..." are times and memory.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::{Duration, Instant};

use db::game_database::GameDatabase;
use db::game_persistence::GamePersistenceWriter;
use domain::league::{CompetitionScope, CompetitionType, FixtureCompetition, FixtureStatus};
use domain::player::SquadRole;
use domain::stats::StatsState;
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::Game;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::wage_budget::wage_snapshot;
use season_harness::worlds::{Scope, WorldSpec};

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn hwm_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find(|l| l.starts_with("VmHWM"))
        .and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0)
}

fn reset_hwm() {
    let _ = std::fs::write("/proc/self/clear_refs", "5");
}

fn today(game: &Game) -> String {
    game.clock.current_date.format("%Y-%m-%d").to_string()
}

fn pct(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn sorted(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

/// The domestic league the user's club is in, as its clubs' ids.
fn users_league(game: &Game) -> (String, HashSet<String>) {
    let user = game.manager.team_id.clone().unwrap_or_default();
    game.competitions
        .iter()
        .filter(|c| c.kind == CompetitionType::League && c.scope == CompetitionScope::Domestic)
        .find(|c| c.participant_ids.iter().any(|id| *id == user))
        .map(|c| (c.id.clone(), c.participant_ids.iter().cloned().collect()))
        .unwrap_or_default()
}

#[derive(Default, Clone)]
struct Results {
    n: u64,
    goals: u64,
    home: u64,
    draw: u64,
    away: u64,
}

impl Results {
    fn add(&mut self, h: u8, a: u8) {
        self.n += 1;
        self.goals += u64::from(h) + u64::from(a);
        match h.cmp(&a) {
            std::cmp::Ordering::Greater => self.home += 1,
            std::cmp::Ordering::Equal => self.draw += 1,
            std::cmp::Ordering::Less => self.away += 1,
        }
    }
    fn show(&self) -> String {
        let n = self.n.max(1) as f64;
        format!(
            "n={} gpm={:.3} HDA={:.1}/{:.1}/{:.1}",
            self.n,
            self.goals as f64 / n,
            100.0 * self.home as f64 / n,
            100.0 * self.draw as f64 / n,
            100.0 * self.away as f64 / n
        )
    }
}

#[derive(Default)]
struct Season {
    engine: u64,
    engine_friendly: u64,
    scored_in: u64,
    scored_in_friendly: u64,
    scored_before: u64,
    /// (engine?, user's league?)
    league: BTreeMap<(bool, bool), Results>,
    club_matches: HashMap<String, u32>,
    no_side: Vec<String>,
    followed_no_report: Vec<String>,
    condition: Vec<(String, f64)>,
    new_injuries: BTreeMap<(&'static str, bool), u64>,
    injured_share: BTreeMap<bool, (f64, u64)>,
    min_senior: Option<(usize, String, String)>,
    top_records: u64,
    top_short: u64,
    top_unfilled: u64,
    top_signed: u64,
    top_promoted: u64,
    transfers: Vec<(String, usize)>,
    loans: Vec<(String, usize)>,
    transfer_days: BTreeMap<usize, u64>,
    user_offers: u64,
    user_loan_offers: u64,
    messages: u64,
    news: u64,
    days: Vec<(Duration, String)>,
}

struct Probe {
    save: std::path::PathBuf,
    stats: StatsState,
    start: String,
    day: String,
    last: Instant,
    rollover_from: Instant,
    s: Season,
    /// Filled before the rollover, printed after it.
    end_lines: Vec<String>,
    seen_fixtures: HashSet<(String, String, String)>,
    pending_condition: Vec<(String, f64)>,
    senior: HashMap<String, usize>,
    players: HashMap<String, (Option<String>, bool, bool)>,
    national_today: HashSet<String>,
    seen_transfers: HashSet<(String, String, String, String)>,
    seen_loans: HashSet<(String, String, String, String)>,
    seen_offers: HashSet<String>,
    seen_messages: HashSet<String>,
    seen_news: HashSet<String>,
    seen_top: usize,
    seen_awards: HashSet<(Option<String>, u32)>,
    league_names: HashMap<String, String>,
}

impl Probe {
    fn scan_fixtures(&mut self, game: &Game) {
        let clubs: HashSet<&str> = game.teams.iter().map(|t| t.id.as_str()).collect();
        let (user_league, _) = users_league(game);
        for c in &game.competitions {
            if c.kind == CompetitionType::League {
                self.league_names.insert(c.id.clone(), c.name.clone());
            }
            let followed = game.competition_in_active_scope(c);
            for f in &c.fixtures {
                if f.status != FixtureStatus::Completed
                    || !clubs.contains(f.home_team_id.as_str())
                    || !clubs.contains(f.away_team_id.as_str())
                {
                    continue;
                }
                let Some(r) = f.result.as_ref() else { continue };
                if !self
                    .seen_fixtures
                    .insert((c.id.clone(), f.id.clone(), f.date.clone()))
                {
                    continue;
                }
                let played = r.report.is_some();
                let friendly = !f.competition.is_competitive();
                let before = f.date < self.start;
                for id in [&f.home_team_id, &f.away_team_id]
                    .into_iter()
                    .filter(|_| !before)
                {
                    *self.s.club_matches.entry(id.clone()).or_default() += 1;
                }
                if played {
                    self.s.engine += 1;
                    self.s.engine_friendly += u64::from(friendly);
                } else if before {
                    self.s.scored_before += 1;
                } else {
                    self.s.scored_in += 1;
                    self.s.scored_in_friendly += u64::from(friendly);
                }
                if c.kind == CompetitionType::League
                    && f.competition == FixtureCompetition::League
                    && !before
                {
                    self.s
                        .league
                        .entry((played, c.id == user_league))
                        .or_default()
                        .add(r.home_goals, r.away_goals);
                }
                if played || before {
                    continue;
                }
                let size = |id: &String| self.senior.get(id).copied().unwrap_or(0);
                let line = format!(
                    "{} {} {}({} seniors) v {}({} seniors) {}-{}",
                    f.date,
                    c.id,
                    game.team_name_or_id(&f.home_team_id),
                    size(&f.home_team_id),
                    game.team_name_or_id(&f.away_team_id),
                    size(&f.away_team_id),
                    r.home_goals,
                    r.away_goals
                );
                let why = serde_json::to_value(r).unwrap()["unplayed"].clone();
                if why == "NoSideToField" {
                    self.s.no_side.push(line.clone());
                }
                if followed {
                    self.s.followed_no_report.push(line);
                }
            }
        }
    }

    /// Condition of the best eleven fit seniors of each club that plays on the clock's date.
    fn condition_before_today(&mut self, game: &Game) {
        let date = today(game);
        let clubs: HashSet<&str> = game.teams.iter().map(|t| t.id.as_str()).collect();
        let mut playing: BTreeSet<&str> = BTreeSet::new();
        for c in &game.competitions {
            for f in &c.fixtures {
                if f.date == date
                    && f.status == FixtureStatus::Scheduled
                    && clubs.contains(f.home_team_id.as_str())
                    && clubs.contains(f.away_team_id.as_str())
                {
                    playing.insert(&f.home_team_id);
                    playing.insert(&f.away_team_id);
                }
            }
        }
        let mut fit: HashMap<&str, Vec<(u8, &str, u8)>> = HashMap::new();
        for p in &game.players {
            if let Some(t) = p.team_id.as_deref()
                && !p.retired
                && p.injury.is_none()
                && p.squad_role == SquadRole::Senior
                && playing.contains(t)
            {
                fit.entry(t).or_default().push((p.ovr, &p.id, p.condition));
            }
        }
        self.pending_condition = playing
            .iter()
            .filter_map(|club| {
                let squad = fit.get_mut(club)?;
                squad.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
                let eleven: Vec<f64> = squad.iter().take(11).map(|p| f64::from(p.2)).collect();
                Some((club.to_string(), mean(&eleven)))
            })
            .collect();
    }

    /// Everything that is told apart by comparing with the day before. `date` is the day played.
    fn observe(&mut self, game: &Game, date: &str, count: bool) {
        let clubs: HashMap<&str, usize> = game
            .teams
            .iter()
            .enumerate()
            .map(|(i, t)| (t.id.as_str(), i))
            .collect();
        let (_, mine) = users_league(game);
        let user = game.manager.team_id.clone().unwrap_or_default();
        let club_played: HashSet<&str> = game
            .competitions
            .iter()
            .flat_map(|c| c.fixtures.iter())
            .filter(|f| f.date == date && f.status == FixtureStatus::Completed)
            .flat_map(|f| [f.home_team_id.as_str(), f.away_team_id.as_str()])
            .collect();

        // Squads of the national teams that played on `date`.
        let nations: HashSet<&str> = game.national_teams.iter().map(|n| n.id.as_str()).collect();
        let nations_played: HashSet<&str> = game
            .competitions
            .iter()
            .flat_map(|c| c.fixtures.iter())
            .chain(game.national_teams.iter().flat_map(|n| n.fixtures.iter()))
            .filter(|f| f.date == date && f.status == FixtureStatus::Completed)
            .flat_map(|f| [f.home_team_id.as_str(), f.away_team_id.as_str()])
            .filter(|id| nations.contains(id))
            .collect();
        for n in &game.national_teams {
            if nations_played.contains(n.id.as_str()) {
                self.national_today
                    .extend(n.squad_player_ids.iter().cloned());
            }
        }

        let top: Vec<_> = game.squad_floor_top_ups[self.seen_top..].to_vec();
        self.seen_top = game.squad_floor_top_ups.len();
        let topped: HashSet<&str> = top.iter().map(|t| t.team_id.as_str()).collect();
        for t in &top {
            self.s.top_records += 1;
            self.s.top_short += t.short.iter().map(|x| x.1 as u64).sum::<u64>();
            self.s.top_unfilled += t.unfilled.iter().map(|x| x.1 as u64).sum::<u64>();
        }

        let mut now = HashMap::with_capacity(game.players.len());
        let mut senior: HashMap<String, usize> = HashMap::new();
        let mut injured: HashMap<&str, usize> = HashMap::new();
        for p in &game.players {
            let is_senior = p.squad_role == SquadRole::Senior;
            let hurt = p.injury.is_some();
            if let Some(t) = p.team_id.as_deref()
                && !p.retired
            {
                if is_senior {
                    *senior.entry(t.to_string()).or_default() += 1;
                    if hurt {
                        *injured.entry(t).or_default() += 1;
                    }
                }
                if count && let Some((old_team, was_hurt, was_senior)) = self.players.get(&p.id) {
                    if hurt && !*was_hurt && clubs.contains_key(t) {
                        let how = if self.national_today.contains(&p.id) {
                            "international"
                        } else if club_played.contains(t) {
                            "match"
                        } else {
                            "training_or_other"
                        };
                        *self
                            .s
                            .new_injuries
                            .entry((how, mine.contains(t)))
                            .or_default() += 1;
                    }
                    if topped.contains(t) {
                        if old_team.is_none() {
                            self.s.top_signed += 1;
                        } else if old_team.as_deref() == Some(t) && !*was_senior && is_senior {
                            self.s.top_promoted += 1;
                        }
                    }
                }
            }
            now.insert(p.id.clone(), (p.team_id.clone(), hurt, is_senior));
            if let Some(l) = &p.active_loan {
                let key = (
                    p.id.clone(),
                    l.parent_team_id.clone(),
                    l.loan_team_id.clone(),
                    l.start_date.clone(),
                );
                if self.seen_loans.insert(key)
                    && count
                    && l.parent_team_id != user
                    && l.loan_team_id != user
                    && clubs.contains_key(l.parent_team_id.as_str())
                    && let Some(&i) = clubs.get(l.loan_team_id.as_str())
                {
                    self.s.loans.push((
                        game.teams[i].football_nation.clone(),
                        i * 10 / game.teams.len(),
                    ));
                }
            }
            if p.team_id.as_deref() == Some(user.as_str()) {
                for o in &p.transfer_offers {
                    if self.seen_offers.insert(format!("t{}", o.id)) && count {
                        self.s.user_offers += 1;
                    }
                }
                for o in &p.loan_offers {
                    if self.seen_offers.insert(format!("l{}", o.id)) && count {
                        self.s.user_loan_offers += 1;
                    }
                }
            }
        }
        self.players = now;
        self.senior = senior;

        if count {
            for team in &game.teams {
                let n = self.senior.get(&team.id).copied().unwrap_or(0);
                if self.s.min_senior.as_ref().is_none_or(|m| n < m.0) {
                    self.s.min_senior = Some((n, team.name.clone(), date.to_string()));
                }
                if n > 0 {
                    let share =
                        injured.get(team.id.as_str()).copied().unwrap_or(0) as f64 / n as f64;
                    let e = self
                        .s
                        .injured_share
                        .entry(mine.contains(&team.id))
                        .or_default();
                    e.0 += share;
                    e.1 += 1;
                }
            }
        }

        let mut today_count = 0;
        for c in &game.competitions {
            for t in &c.transfer_log {
                let key = (
                    t.date.clone(),
                    t.from_team_id.clone(),
                    t.to_team_id.clone(),
                    t.player_id.clone(),
                );
                if self.seen_transfers.insert(key)
                    && count
                    && t.from_team_id != user
                    && t.to_team_id != user
                    && clubs.contains_key(t.from_team_id.as_str())
                    && let Some(&i) = clubs.get(t.to_team_id.as_str())
                {
                    today_count += 1;
                    self.s.transfers.push((
                        game.teams[i].football_nation.clone(),
                        i * 10 / game.teams.len(),
                    ));
                }
            }
        }
        if count && today_count > 0 {
            *self.s.transfer_days.entry(today_count).or_default() += 1;
        }

        for m in game.messages.iter().chain(&game.archived_messages) {
            if !self.seen_messages.contains(&m.id) {
                self.seen_messages.insert(m.id.clone());
                if count {
                    self.s.messages += 1;
                }
            }
        }
        for n in &game.news {
            if !self.seen_news.contains(&n.id) {
                self.seen_news.insert(n.id.clone());
                if count {
                    self.s.news += 1;
                }
            }
        }
    }
}

impl SeasonObserver for Probe {
    fn on_stats_captured(&mut self, stats: &StatsState) {
        for r in &stats.player_matches {
            if r.competition == FixtureCompetition::InternationalNation {
                self.national_today.insert(r.player_id.clone());
            }
        }
        self.stats
            .player_matches
            .extend(stats.player_matches.iter().cloned());
        self.stats
            .team_matches
            .extend(stats.team_matches.iter().cloned());
    }

    fn on_day_end(&mut self, game: &Game, _: u32, _: u32) {
        let took = self.last.elapsed();
        let date = std::mem::take(&mut self.day);
        self.s.days.push((took, date.clone()));
        let c = std::mem::take(&mut self.pending_condition);
        self.s.condition.extend(c);
        self.scan_fixtures(game);
        self.observe(game, &date, true);
        self.national_today.clear();
        self.day = today(game);
        self.condition_before_today(game);
        self.last = Instant::now();
    }

    fn on_before_rollover(&mut self, game: &Game, _: u32) {
        self.scan_fixtures(game);
        let (_, mine) = users_league(game);
        let user = game.manager.team_id.clone().unwrap_or_default();
        let mut out = Vec::new();

        // 6: condition
        let mut by_matches: Vec<(&String, &u32)> = self.s.club_matches.iter().collect();
        by_matches.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        let tenth = by_matches.len().div_ceil(10);
        let busy: HashSet<&String> = by_matches.iter().take(tenth).map(|x| x.0).collect();
        let show = |v: Vec<f64>| {
            let v = sorted(v);
            let below = v.iter().filter(|x| **x < 70.0).count();
            format!(
                "mean={:.2} p10={:.2} below70={:.2}% samples={}",
                mean(&v),
                pct(&v, 0.1),
                100.0 * below as f64 / v.len().max(1) as f64,
                v.len()
            )
        };
        let group = |f: &dyn Fn(&String) -> bool| {
            self.s
                .condition
                .iter()
                .filter(|(c, _)| f(c))
                .map(|x| x.1)
                .collect::<Vec<f64>>()
        };
        out.push(format!(
            "6a_busiest_tenth clubs={tenth} matches={}..{} {}",
            by_matches.get(tenth.saturating_sub(1)).map_or(0, |x| *x.1),
            by_matches.first().map_or(0, |x| *x.1),
            show(group(&|c| busy.contains(c)))
        ));
        out.push(format!(
            "6b_user_league {}",
            show(group(&|c| mine.contains(c)))
        ));
        out.push(format!(
            "6c_everybody_else {}",
            show(group(&|c| !busy.contains(c) && !mine.contains(c)))
        ));

        // 7: AI clubs' money
        let rows: Vec<_> = wage_snapshot(game)
            .into_iter()
            .filter(|r| !r.is_user)
            .collect();
        let cash = sorted(rows.iter().map(|r| r.cash as f64).collect());
        let ratio = sorted(rows.iter().map(|r| r.bill_to_budget()).collect());
        out.push(format!(
            "7_cash clubs={} median={:.0} p10={:.0} negative={} lowest={:.0}",
            rows.len(),
            pct(&cash, 0.5),
            pct(&cash, 0.1),
            cash.iter().filter(|c| **c < 0.0).count(),
            pct(&cash, 0.0)
        ));
        out.push(format!(
            "7_wage_ratio median={:.3} p90={:.3} above1.0={} above1.1={}",
            pct(&ratio, 0.5),
            pct(&ratio, 0.9),
            ratio.iter().filter(|r| **r > 1.0).count(),
            ratio.iter().filter(|r| **r > 1.1).count()
        ));

        // 8, 12
        let clubs: HashSet<&str> = game.teams.iter().map(|t| t.id.as_str()).collect();
        let mut senior: HashMap<&str, usize> = clubs.iter().map(|c| (*c, 0)).collect();
        let (mut ovr, mut ages) = (Vec::new(), Vec::new());
        let date = game.clock.current_date.date_naive();
        for p in &game.players {
            let Some(t) = p.team_id.as_deref() else {
                continue;
            };
            if p.retired || !clubs.contains(t) {
                continue;
            }
            if p.squad_role == SquadRole::Senior {
                *senior.get_mut(t).unwrap() += 1;
            }
            ovr.push(f64::from(p.ovr));
            ages.push(f64::from(
                domain::age::age_on_or_unknown(date, &p.date_of_birth) as u32,
            ));
        }
        let offers: usize = game
            .players
            .iter()
            .filter(|p| p.team_id.as_deref() == Some(user.as_str()))
            .map(|p| p.transfer_offers.len())
            .sum();
        out.push(format!(
            "10_at_season_end transfer_offers_on_user_players={offers} news_in_game={}",
            game.news.len()
        ));
        let sizes = sorted(senior.values().map(|n| *n as f64).collect());
        out.push(format!(
            "8_senior_squad smallest={} p10={} median={} largest={}",
            pct(&sizes, 0.0),
            pct(&sizes, 0.1),
            pct(&sizes, 0.5),
            pct(&sizes, 1.0)
        ));
        let m = mean(&ovr);
        let sd = (ovr.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / ovr.len() as f64).sqrt();
        out.push(format!(
            "12_ovr players={} mean={m:.3} sd={sd:.3} at85plus={} mean_age={:.3}",
            ovr.len(),
            ovr.iter().filter(|x| **x >= 85.0).count(),
            mean(&ages)
        ));
        self.end_lines = out;
        self.rollover_from = Instant::now();
    }

    fn on_season_end(&mut self, game: &Game, _: &EndOfSeasonSummary, season: u32) {
        let rollover = self.rollover_from.elapsed();
        let peak = hwm_mb();
        // Whatever the rollover itself completed, moved or posted belongs to the season it closed.
        self.scan_fixtures(game);
        let date = std::mem::take(&mut self.day);
        self.observe(game, &date, true);

        let mut days = std::mem::take(&mut self.s.days);
        let total: Duration = days.iter().map(|d| d.0).sum::<Duration>() + rollover;
        let n = days.len();
        days.sort();
        let at = |p: f64| &days[((n - 1) as f64 * p).round() as usize];
        let (slow, slow_date) = at(1.0);
        println!(
            "T {season} time total={:.1}s days={n} median={:.1}ms p99={:.1}ms slowest={:.1}ms@{slow_date} rollover={:.3}s",
            total.as_secs_f64(),
            at(0.5).0.as_secs_f64() * 1e3,
            at(0.99).0.as_secs_f64() * 1e3,
            slow.as_secs_f64() * 1e3,
            rollover.as_secs_f64()
        );

        reset_hwm();
        let db = GameDatabase::open(&self.save).unwrap();
        let mut saves = Vec::new();
        for _ in 0..3 {
            let started = Instant::now();
            GamePersistenceWriter::write_game_and_stats(&db, game, &self.stats, "probe", "Probe")
                .unwrap();
            saves.push(started.elapsed().as_secs_f64());
        }
        drop(db);
        let len = |p: &std::path::Path| std::fs::metadata(p).map_or(0, |m| m.len());
        let wal = std::path::PathBuf::from(format!("{}-wal", self.save.display()));
        println!(
            "T {season} save carrying={:.3}s unchanged={:.3}s,{:.3}s file={:.3}MB wal={:.3}MB",
            saves[0],
            saves[1],
            saves[2],
            len(&self.save) as f64 / 1e6,
            len(&wal) as f64 / 1e6
        );
        println!(
            "T {season} peak_memory season={peak:.0}MiB save={:.0}MiB",
            hwm_mb()
        );

        let s = std::mem::take(&mut self.s);
        let d = |line: String| println!("D {season} {line}");
        d(format!(
            "3_matches engine={} (friendly {}) scored_in_career={} (friendly {}) scored_before_career={} team_rows={}",
            s.engine,
            s.engine_friendly,
            s.scored_in,
            s.scored_in_friendly,
            s.scored_before,
            self.stats.team_matches.len()
        ));
        for ((played, mine), r) in &s.league {
            d(format!(
                "3_league {} {} {}",
                if *played { "engine" } else { "scored" },
                if *mine { "user_league" } else { "rest" },
                r.show()
            ));
        }
        for played in [true, false] {
            let mut all = Results::default();
            for ((p, _), r) in &s.league {
                if *p == played {
                    all.n += r.n;
                    all.goals += r.goals;
                    all.home += r.home;
                    all.draw += r.draw;
                    all.away += r.away;
                }
            }
            d(format!(
                "3_league {} all {}",
                if played { "engine" } else { "scored" },
                all.show()
            ));
        }
        for (tag, list) in [
            ("4_no_side_to_field", &s.no_side),
            ("4_followed_no_report", &s.followed_no_report),
        ] {
            let mut list = list.clone();
            list.sort();
            d(format!("{tag} count={}", list.len()));
            for line in list {
                d(format!("{tag}_case {line}"));
            }
        }
        d(format!(
            "4_floor top_ups={} players_short={} unfilled={} signed={} promoted={}",
            s.top_records, s.top_short, s.top_unfilled, s.top_signed, s.top_promoted
        ));
        let (_, mine) = users_league(game);
        let (mine_n, others_n) = (mine.len(), game.teams.len() - mine.len());
        for how in ["match", "training_or_other", "international"] {
            let get = |m: bool| s.new_injuries.get(&(how, m)).copied().unwrap_or(0);
            d(format!(
                "5_injuries {how} user_league={} per_club={:.2} others={} per_club={:.2}",
                get(true),
                get(true) as f64 / mine_n.max(1) as f64,
                get(false),
                get(false) as f64 / others_n.max(1) as f64
            ));
        }
        let share = |m: bool| {
            s.injured_share
                .get(&m)
                .map_or(0.0, |(sum, n)| 100.0 * sum / *n as f64)
        };
        let both: (f64, u64) = s
            .injured_share
            .values()
            .fold((0.0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
        d(format!(
            "5_injured_share user_league={:.2}% others={:.2}% all={:.2}%",
            share(true),
            share(false),
            100.0 * both.0 / both.1 as f64
        ));
        for line in std::mem::take(&mut self.end_lines) {
            d(line);
        }
        let min = s.min_senior.unwrap_or_default();
        d(format!(
            "8_smallest_on_any_day {} ({} on {})",
            min.0, min.1, min.2
        ));
        for (tag, list) in [("9_transfers", &s.transfers), ("9_loans", &s.loans)] {
            let mut tenths = [0u32; 10];
            let mut nations: BTreeMap<&str, u32> = BTreeMap::new();
            for (n, t) in list {
                tenths[*t] += 1;
                *nations.entry(n).or_default() += 1;
            }
            d(format!("{tag} total={} by_tenth={:?}", list.len(), tenths));
            d(format!("{tag}_by_country {nations:?}"));
        }
        d(format!(
            "9_days_with_n_ai_transfers {:?} limit_reached_days={}",
            s.transfer_days,
            s.transfer_days
                .iter()
                .filter(|(n, _)| **n >= 2)
                .map(|x| x.1)
                .sum::<u64>()
        ));
        d(format!(
            "10_desk new_transfer_offers={} new_loan_offers={} inbox={} news_published={} news_after_rollover={}",
            s.user_offers,
            s.user_loan_offers,
            s.messages,
            s.news,
            game.news.len()
        ));
        let records: Vec<_> = game
            .world_history
            .season_awards
            .iter()
            .filter(|r| r.competition_id.is_some())
            .collect();
        // The history keeps the latest season first, so new records are told by league and season.
        let new: Vec<_> = records
            .iter()
            .filter(|r| {
                self.seen_awards
                    .insert((r.competition_id.clone(), r.season))
            })
            .collect();
        let name = |id: &Option<String>| {
            let id = id.clone().unwrap_or_default();
            self.league_names.get(&id).cloned().unwrap_or(id)
        };
        let mut lacking: Vec<String> = new
            .iter()
            .filter(|r| r.golden_boot.is_none())
            .map(|r| name(&r.competition_id))
            .collect();
        lacking.sort();
        d(format!(
            "11_awards recorded={} golden_boot={} player_of_year={} manager={} lacking_boot={lacking:?}",
            new.len(),
            new.iter().filter(|r| r.golden_boot.is_some()).count(),
            new.iter().filter(|r| r.player_of_year.is_some()).count(),
            new.iter().filter(|r| r.manager_of_season.is_some()).count()
        ));

        self.day = today(game);
        self.condition_before_today(game);
        reset_hwm();
        self.last = Instant::now();
    }
}

#[test]
#[ignore = "measurement"]
fn measure() {
    let seed = env("SEED", 1);
    let seasons = env("SEASONS", 3) as u32;
    let scope = match std::env::var("SCOPE").as_deref() {
        Ok("everything") => Scope::Everything,
        _ => Scope::Followed,
    };
    let mut game = WorldSpec::shipped(seed).with_scope(scope).build().unwrap();
    let save = std::env::temp_dir().join(format!("measure-1680-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&save);
    let mut probe = Probe {
        save: save.clone(),
        stats: StatsState::default(),
        start: game.clock.start_date.format("%Y-%m-%d").to_string(),
        day: today(&game),
        last: Instant::now(),
        rollover_from: Instant::now(),
        s: Season::default(),
        end_lines: Vec::new(),
        seen_fixtures: HashSet::new(),
        pending_condition: Vec::new(),
        senior: HashMap::new(),
        players: HashMap::new(),
        national_today: HashSet::new(),
        seen_transfers: HashSet::new(),
        seen_loans: HashSet::new(),
        seen_offers: HashSet::new(),
        seen_messages: HashSet::new(),
        seen_news: HashSet::new(),
        seen_top: 0,
        seen_awards: HashSet::new(),
        league_names: HashMap::new(),
    };
    // The opening state is the day before the first day.
    probe.observe(&game, "", false);
    println!(
        "D 0 world clubs={} players={} start={} user={} opening_loans={}",
        game.teams.len(),
        game.players.len(),
        probe.start,
        game.team_name_or_id(&game.manager.team_id.clone().unwrap()),
        probe.seen_loans.len()
    );
    probe.seen_awards = game
        .world_history
        .season_awards
        .iter()
        .filter(|r| r.competition_id.is_some())
        .map(|r| (r.competition_id.clone(), r.season))
        .collect();
    probe.condition_before_today(&game);
    reset_hwm();
    probe.last = Instant::now();
    run_seasons(&mut game, RunOptions::seasons(seasons), &mut probe).unwrap();
    let _ = std::fs::remove_file(&save);
}
