//! Why players stay without a club, and why youngsters are picked over them (#1694).
//!
//! Measurement only, `#[ignore]`d and run in the cloud in release mode. It plays the world the
//! settled-distribution gate plays and writes raw rows; `scripts/youth_free_agents.py` makes the
//! tables from them, so a new question does not need a new run.
//!
//! `OFM_MEASURE_SEED=1 OFM_MEASURE_SEASONS=20 OFM_MEASURE_OUT=<folder> cargo test --release -p season-harness --test measure_youth_free_agents -- --ignored --nocapture`
//!
//! The files, players and clubs as numbers in the order they were first seen:
//! * `players.csv`: everyone who was ever in the world, once: birth, group, nation, where he began.
//! * `census.csv`: every player on both sides of each rollover, and at the opening.
//! * `moves.csv`: every change of club, registration or squad role, each day it happens.
//! * `events.jsonl`: what `ofm_core::squad_probe` saw clubs decide.
//! * `prospects.jsonl`: the free agents of A tier (rating or potential) against every AI club, on the
//!   first of each month and at each season's end.
//! * `clubs.csv`: each club's squad, academy and money at each season's end.
//! * `floor.csv`: each club under the squad floor at the end of a day, and each emergency top-up.
//!
//! `OFM_MEASURE_TRAIL=1` also prints the world's fingerprint, for `measure_trail_hash` to be compared
//! with on a tree without the probe.

use std::collections::HashMap;
use std::fs::File;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use chrono::{Datelike, NaiveDate};
use domain::player::{Player, Position, SquadRole};
use ofm_core::end_of_season::EndOfSeasonSummary;
use ofm_core::game::Game;
use ofm_core::squad_floor::{MIN_PLAYERS_PER_GROUP, MIN_SENIOR_PLAYERS};
use ofm_core::squad_probe;
use season_harness::distribution::distribution_report;
use season_harness::driver::{RunOptions, SeasonObserver, run_seasons};
use season_harness::economy::{Membership, membership, season_rows_in};
use season_harness::fingerprint::{Cadence, Trail};
use season_harness::worlds::WorldSpec;
use serde_json::{Value, json};

/// Numbers for the long ids, from 1; 0 is nobody.
#[derive(Default)]
struct Numbers(HashMap<String, u32>);

impl Numbers {
    fn of(&mut self, id: &str) -> u32 {
        if let Some(number) = self.0.get(id) {
            return *number;
        }
        let next = self.0.len() as u32 + 1;
        self.0.insert(id.to_string(), next);
        next
    }

    fn maybe(&mut self, id: Option<&str>) -> u32 {
        id.map_or(0, |id| self.of(id))
    }
}

/// Where a player stands: whose contract he is on, where he is registered, in which squad.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Place {
    owner: u32,
    registered: u32,
    youth: bool,
}

impl Place {
    fn text(&self) -> String {
        format!(
            "{},{},{}",
            self.owner,
            self.registered,
            if self.youth { "Y" } else { "S" }
        )
    }
}

struct Known {
    number: u32,
    place: Place,
    seen: u64,
}

struct Files {
    players: BufWriter<File>,
    census: BufWriter<File>,
    moves: BufWriter<File>,
    events: BufWriter<File>,
    prospects: BufWriter<File>,
    clubs: BufWriter<File>,
    floor: BufWriter<File>,
}

fn create(folder: &Path, name: &str, header: &str) -> BufWriter<File> {
    let mut file = BufWriter::new(File::create(folder.join(name)).expect("the file is created"));
    if !header.is_empty() {
        writeln!(file, "{header}").expect("the header is written");
    }
    file
}

impl Files {
    fn new(folder: &Path) -> Self {
        std::fs::create_dir_all(folder).expect("the folder is created");
        Self {
            players: create(
                folder,
                "players.csv",
                "pid,born,grp,nation,first_seen,owner,registered,role,ovr,pot",
            ),
            census: create(
                folder,
                "census.csv",
                "season,phase,pid,ovr,pot,owner,registered,role,wage,contract_end,injured,morale",
            ),
            moves: create(
                folder,
                "moves.csv",
                "season,date,pid,what,from_owner,from_registered,from_role,to_owner,to_registered,to_role,ovr,pot",
            ),
            events: create(folder, "events.jsonl", ""),
            prospects: create(folder, "prospects.jsonl", ""),
            clubs: create(
                folder,
                "clubs.csv",
                "season,club,user,group,tier,reputation,cash,income,wages,upkeep,result,player_wages,staff_wages,budget,bill,gk,def,mid,fwd,academy,academy_wages,transfers_in,transfers_out,matchday,sponsorship,commercial,campaigns,prizes,other,fees_in,fees_out,loan_fees,board_support,terminations",
            ),
            floor: create(
                folder,
                "floor.csv",
                "season,date,club,user,what,gk,def,mid,fwd",
            ),
        }
    }

    fn flush(&mut self) {
        for file in [
            &mut self.players,
            &mut self.census,
            &mut self.moves,
            &mut self.events,
            &mut self.prospects,
            &mut self.clubs,
            &mut self.floor,
        ] {
            file.flush().expect("the rows are written");
        }
    }
}

fn group_of(position: &Position) -> usize {
    let group = position.to_group_position();
    MIN_PLAYERS_PER_GROUP
        .iter()
        .position(|(of, _)| *of == group)
        .expect("every position is in a group")
}

struct Probe {
    files: Files,
    players: Numbers,
    clubs: Numbers,
    known: HashMap<String, Known>,
    looks: u64,
    season: u32,
    top_ups_seen: usize,
    posts_seen: usize,
    membership: Option<Membership>,
    trail: Option<Trail>,
    started: Instant,
}

impl Probe {
    fn new(folder: &Path, trail: bool) -> Self {
        Self {
            files: Files::new(folder),
            players: Numbers::default(),
            clubs: Numbers::default(),
            known: HashMap::new(),
            looks: 0,
            season: 0,
            top_ups_seen: 0,
            posts_seen: 0,
            membership: None,
            trail: trail.then(|| Trail::new(Cadence::Weekly)),
            started: Instant::now(),
        }
    }

    fn open(&mut self, game: &Game) {
        for team in &game.teams {
            self.clubs.of(&team.id);
        }
        self.look(game, today(game));
        self.census(game, "after");
        self.club_rows(game, None);
        self.prospects(game, "end");
        self.posts_seen = game.cash_journal.len();
        self.top_ups_seen = game.squad_floor_top_ups.len();
        self.files.flush();
        print_world(game, 0);
    }

    fn place_of(&mut self, player: &Player) -> Place {
        Place {
            owner: self.clubs.maybe(player.contract_club_id()),
            registered: self.clubs.maybe(player.team_id.as_deref()),
            youth: player.squad_role == SquadRole::Youth,
        }
    }

    /// Finds who is new, who has gone and who has changed place since the last look.
    fn look(&mut self, game: &Game, on: NaiveDate) {
        self.looks += 1;
        let season = self.season;
        for player in game.players.iter().filter(|player| !player.retired) {
            let place = self.place_of(player);
            if let Some(known) = self.known.get_mut(&player.id) {
                known.seen = self.looks;
                if known.place == place {
                    continue;
                }
                writeln!(
                    self.files.moves,
                    "{season},{on},{},moved,{},{},{},{}",
                    known.number,
                    known.place.text(),
                    place.text(),
                    player.ovr,
                    player.potential
                )
                .expect("the move is written");
                known.place = place;
                continue;
            }
            let number = self.players.of(&player.id);
            writeln!(
                self.files.players,
                "{number},{},{},{},{on},{},{},{}",
                player.date_of_birth,
                group_of(&player.position),
                player.nationality.replace(',', " "),
                place.text(),
                player.ovr,
                player.potential
            )
            .expect("the player is written");
            if self.looks > 1 {
                writeln!(
                    self.files.moves,
                    "{season},{on},{number},new,0,0,-,{},{},{}",
                    place.text(),
                    player.ovr,
                    player.potential
                )
                .expect("the arrival is written");
            }
            self.known.insert(
                player.id.clone(),
                Known {
                    number,
                    place,
                    seen: self.looks,
                },
            );
        }
        let looks = self.looks;
        let mut gone: Vec<(u32, Place)> = Vec::new();
        self.known.retain(|_, known| {
            if known.seen != looks {
                gone.push((known.number, known.place));
            }
            known.seen == looks
        });
        gone.sort_unstable_by_key(|(number, _)| *number);
        for (number, place) in gone {
            writeln!(
                self.files.moves,
                "{season},{on},{number},gone,{},0,0,-,0,0",
                place.text()
            )
            .expect("the departure is written");
        }
    }

    fn census(&mut self, game: &Game, phase: &str) {
        for player in game.players.iter().filter(|player| !player.retired) {
            let place = self.place_of(player);
            let number = self.players.of(&player.id);
            writeln!(
                self.files.census,
                "{},{phase},{number},{},{},{},{},{},{},{}",
                self.season,
                player.ovr,
                player.potential,
                place.text(),
                player.wage(),
                player.contract_end().unwrap_or(""),
                u8::from(player.injury.is_some()),
                player.morale
            )
            .expect("the census is written");
        }
    }

    /// Long ids to numbers, wherever the event has one.
    fn numbered(&mut self, value: &mut Value) {
        match value {
            Value::Object(fields) => {
                for (name, field) in fields.iter_mut() {
                    let number = match (name.as_str(), field.as_str()) {
                        ("pid", Some(id)) => Some(self.players.of(id)),
                        ("club", Some(id)) => Some(self.clubs.of(id)),
                        _ => None,
                    };
                    match number {
                        Some(number) => *field = json!(number),
                        None => self.numbered(field),
                    }
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|item| self.numbered(item)),
            _ => {}
        }
    }

    fn write_events(&mut self) {
        for event in squad_probe::take() {
            let mut row = serde_json::to_value(&event).expect("an event is JSON");
            self.numbered(&mut row);
            row["s"] = json!(self.season);
            writeln!(self.files.events, "{row}").expect("the event is written");
        }
    }

    fn write_repeats(&mut self) {
        for (club, group, times) in squad_probe::take_repeats() {
            let club = self.clubs.of(&club);
            let row = json!({"t": "Repeats", "s": self.season, "club": club, "grp": group, "times": times});
            writeln!(self.files.events, "{row}").expect("the count is written");
        }
    }

    fn prospects(&mut self, game: &Game, when: &str) {
        let on = today(game).to_string();
        for prospect in squad_probe::prospects(game) {
            let mut row = serde_json::to_value(&prospect).expect("a prospect is JSON");
            self.numbered(&mut row);
            row["s"] = json!(self.season);
            row["on"] = json!(on);
            row["when"] = json!(when);
            writeln!(self.files.prospects, "{row}").expect("the prospect is written");
        }
    }

    /// Clubs under the floor when the day ends, and the emergency top-ups of the day.
    fn floor(&mut self, game: &Game, on: NaiveDate) {
        let user = game.manager.team_id.as_deref();
        let mut seniors: HashMap<&str, [usize; 4]> = HashMap::new();
        for player in &game.players {
            if let Some(club) = player.team_id.as_deref()
                && player.squad_role == SquadRole::Senior
            {
                seniors.entry(club).or_default()[group_of(&player.position)] += 1;
            }
        }
        let mut short = Vec::new();
        for team in &game.teams {
            let have = seniors.get(team.id.as_str()).copied().unwrap_or_default();
            let in_groups = MIN_PLAYERS_PER_GROUP
                .iter()
                .zip(have)
                .any(|((_, floor), have)| have < *floor);
            if in_groups || have.iter().sum::<usize>() < MIN_SENIOR_PLAYERS {
                short.push((team.id.clone(), "day_end", have));
            }
        }
        for top_up in game.squad_floor_top_ups.iter().skip(self.top_ups_seen) {
            let what = if top_up.unfilled.is_empty() {
                "topped_up"
            } else {
                "not_filled"
            };
            let have = seniors
                .get(top_up.team_id.as_str())
                .copied()
                .unwrap_or_default();
            short.push((top_up.team_id.clone(), what, have));
        }
        self.top_ups_seen = game.squad_floor_top_ups.len();
        for (club, what, [gk, def, mid, fwd]) in short {
            let is_user = u8::from(Some(club.as_str()) == user);
            let number = self.clubs.of(&club);
            writeln!(
                self.files.floor,
                "{},{on},{number},{is_user},{what},{gk},{def},{mid},{fwd}",
                self.season
            )
            .expect("the shortage is written");
        }
    }

    fn club_rows(&mut self, game: &Game, played_in: Option<Membership>) {
        use domain::finance::CashKind;
        #[derive(Default, Clone, Copy)]
        struct Squad {
            seniors: [usize; 4],
            academy: usize,
            academy_wages: u64,
        }
        let mut squads: HashMap<&str, Squad> = HashMap::new();
        for player in &game.players {
            if player.squad_role == SquadRole::Youth {
                // An academy player on loan is still his own club's.
                if let Some(club) = player.contract_club_id() {
                    let squad = squads.entry(club).or_default();
                    squad.academy += 1;
                    squad.academy_wages += u64::from(player.wage());
                }
            } else if let Some(club) = player.team_id.as_deref() {
                squads.entry(club).or_default().seniors[group_of(&player.position)] += 1;
            }
        }
        let user = game.manager.team_id.as_deref();
        let played_in = played_in.unwrap_or_else(|| membership(game));
        for row in season_rows_in(game, self.posts_seen, &played_in) {
            let squad = squads
                .get(row.club_id.as_str())
                .copied()
                .unwrap_or_default();
            let [gk, def, mid, fwd] = squad.seniors;
            let number = self.clubs.of(&row.club_id);
            writeln!(
                self.files.clubs,
                "{},{number},{},{:?},{},{},{},{},{},{},{},{},{},{},{},{gk},{def},{mid},{fwd},{},{},{},{},{}",
                self.season,
                u8::from(Some(row.club_id.as_str()) == user),
                row.group,
                row.division_tier.unwrap_or(0),
                row.reputation,
                row.closing_cash,
                row.operating_income(),
                row.wages(),
                row.upkeep(),
                row.operating_result(),
                -row.of(CashKind::PlayerWages),
                -row.of(CashKind::StaffWages),
                row.wage_budget,
                row.weekly_wage_bill,
                squad.academy,
                squad.academy_wages,
                row.transfers_in,
                row.transfers_out,
                [
                    CashKind::Matchday,
                    CashKind::Sponsorship,
                    CashKind::CommercialIncome,
                    CashKind::CommercialCampaign,
                    CashKind::PrizeMoney,
                    CashKind::Other,
                    CashKind::TransferFeeIn,
                    CashKind::TransferFeeOut,
                    CashKind::LoanFee,
                    CashKind::BoardSupport,
                    CashKind::ContractTermination,
                ]
                .map(|kind| row.of(kind).to_string())
                .join(",")
            )
            .expect("the club is written");
        }
        self.posts_seen = game.cash_journal.len();
    }
}

fn today(game: &Game) -> NaiveDate {
    game.clock.current_date.date_naive()
}

/// The world as the settled-distribution gate counts it, to compare with a run of the gate.
fn print_world(game: &Game, season: u32) {
    let world = distribution_report(game);
    eprintln!(
        "WORLD season={season} date={} players={} seniors={} S={:.3}% A={:.3}% mean={:.3} ceilingS={:.3}% ceilingA={:.3}% wonderkids={:.3}%",
        today(game),
        world.players,
        world.seniors,
        world.senior_ovr_s_share * 100.0,
        world.senior_ovr_a_share * 100.0,
        world.mean_senior_ovr,
        world.senior_ceiling_s_share * 100.0,
        world.senior_ceiling_a_share * 100.0,
        world.wonderkid_share * 100.0
    );
}

impl SeasonObserver for Probe {
    fn on_stats_captured(&mut self, stats: &domain::stats::StatsState) {
        if let Some(trail) = &mut self.trail {
            trail.on_stats_captured(stats);
        }
    }

    fn on_day_end(&mut self, game: &Game, season: u32, day: u32) {
        self.season = season;
        // The clock has moved on: what was seen happened the day before.
        let on = today(game).pred_opt().expect("a day before");
        self.write_events();
        self.look(game, on);
        self.floor(game, on);
        if today(game).day() == 1 {
            self.prospects(game, "month");
        }
        if let Some(trail) = &mut self.trail {
            trail.on_day_end(game, season, day);
        }
    }

    fn on_before_rollover(&mut self, game: &Game, season: u32) {
        self.season = season;
        self.census(game, "before");
        self.membership = Some(membership(game));
        if let Some(trail) = &mut self.trail {
            trail.on_before_rollover(game, season);
        }
    }

    fn on_season_end(&mut self, game: &Game, summary: &EndOfSeasonSummary, season: u32) {
        self.season = season;
        let on = today(game);
        self.write_events();
        self.write_repeats();
        self.look(game, on);
        self.floor(game, on);
        self.census(game, "after");
        let played_in = self.membership.take();
        self.club_rows(game, played_in);
        self.prospects(game, "end");
        self.files.flush();
        print_world(game, season);
        eprintln!(
            "TIME season={season} seconds={:.0}",
            self.started.elapsed().as_secs_f64()
        );
        if let Some(trail) = &mut self.trail {
            trail.on_season_end(game, summary, season);
        }
    }
}

fn number_from(name: &str, otherwise: u32) -> u32 {
    std::env::var(name).map_or(otherwise, |value| {
        value.parse().expect("the setting is a number")
    })
}

#[test]
#[ignore = "measurement: writes rows, asserts nothing"]
fn measure_youth_and_free_agents() {
    let seed = number_from("OFM_MEASURE_SEED", 1);
    let seasons = number_from("OFM_MEASURE_SEASONS", 2);
    let folder = PathBuf::from(std::env::var_os("OFM_MEASURE_OUT").expect("a folder to write to"));
    let mut game = WorldSpec::shipped(u64::from(seed))
        .build()
        .expect("the world builds");
    let mut probe = Probe::new(&folder, number_from("OFM_MEASURE_TRAIL", 0) == 1);
    eprintln!("RULES {}", ofm_core::trial_rules::in_force());
    squad_probe::start();
    probe.open(&game);
    run_seasons(&mut game, RunOptions::seasons(seasons), &mut probe).expect("the seasons play");
    if let Some(trail) = &probe.trail {
        let mut hasher = DefaultHasher::new();
        trail.text().hash(&mut hasher);
        eprintln!(
            "TRAIL seed={seed} seasons={seasons} {:016x}",
            hasher.finish()
        );
    }
}
