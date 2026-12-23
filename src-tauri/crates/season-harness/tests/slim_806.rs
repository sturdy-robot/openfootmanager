//! Throwaway: table sizes, the slim match-row experiment and the checksum reads. Never merged.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

use db::game_database::GameDatabase;
use db::game_persistence::{GamePersistenceReader, GamePersistenceWriter};
use db::repositories::stats_repo::load_stats_state;
use db::save_index::compute_checksum;
use domain::stats::StatsState;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

fn root() -> PathBuf {
    PathBuf::from(std::env::var("PROBE_DIR").unwrap())
}
fn number(var: &str) -> usize {
    std::env::var(var).unwrap().parse().unwrap()
}
fn len(path: &Path) -> u64 {
    std::fs::metadata(path).unwrap().len()
}
fn mb(bytes: u64) -> f64 {
    bytes as f64 / 1e6
}
fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e3
}
fn sync() {
    assert!(
        std::process::Command::new("sync")
            .status()
            .unwrap()
            .success()
    );
}
fn fresh_copy(from: &Path, to: &Path) {
    let _ = std::fs::remove_file(to);
    std::fs::copy(from, to).unwrap();
    sync();
}
fn one(db: &Connection, q: &str) -> i64 {
    db.query_row(q, [], |r| r.get(0)).unwrap()
}

fn sizes(label: &str, path: &Path) {
    let db = Connection::open(path).unwrap();
    let page = one(&db, "PRAGMA page_size") as u64;
    let pages = one(&db, "PRAGMA page_count") as u64;
    let free = one(&db, "PRAGMA freelist_count") as u64 * page;
    let mut stmt = db
        .prepare(
            "SELECT d.name, COALESCE(m.type, 'table'), SUM(d.pgsize) AS bytes FROM dbstat d
             LEFT JOIN sqlite_master m ON m.name = d.name GROUP BY d.name ORDER BY bytes DESC",
        )
        .unwrap();
    let rows: Vec<(String, String, i64)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let (mut listed, mut small, mut small_n) = (0u64, 0u64, 0);
    for (name, kind, bytes) in &rows {
        let bytes = *bytes as u64;
        if bytes > 1_000_000 {
            listed += bytes;
            eprintln!(
                "SIZE {label} {kind} {name} bytes={bytes} MB={:.3}",
                mb(bytes)
            );
        } else {
            small += bytes;
            small_n += 1;
        }
    }
    let total = len(path);
    eprintln!(
        "SIZE {label} others_1MB_or_less count={small_n} bytes={small} MB={:.3}",
        mb(small)
    );
    eprintln!("SIZE {label} free_pages bytes={free} MB={:.3}", mb(free));
    eprintln!(
        "SIZE {label} FILE bytes={total} MB={:.3} sum_of_parts={} difference={} page_size={page} page_count={pages}",
        mb(total),
        listed + small + free,
        total as i64 - (listed + small + free) as i64
    );
}

#[test]
#[ignore = "measurement"]
fn table_sizes() {
    sizes("season1", &root().join("season1.db"));
    sizes("season3", &root().join("season3.db"));
}

const PLAYER_NUMBERS: &str = "minutes_played, goals, assists, shots, shots_on_target, passes_completed, passes_attempted, tackles_won, interceptions, fouls_committed, yellow_cards, red_cards, rating";
const TEAM_NUMBERS: &str = "possession_pct, shots, shots_on_target, passes_completed, passes_attempted, tackles_won, interceptions, fouls_committed, yellow_cards, red_cards";

fn prefixed(columns: &str, prefix: &str) -> String {
    columns
        .split(", ")
        .map(|c| format!("{prefix}.{c}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every row of both tables, reduced to what would be held once per match.
const MATCH_FACTS: &str = "
  SELECT fixture_id, season, matchday, date, competition, home_team_id, away_team_id, home_goals, away_goals FROM player_match_stats
  UNION ALL
  SELECT fixture_id, season, matchday, date, competition, home_team_id, away_team_id,
    CASE WHEN team_id = home_team_id THEN goals_for ELSE goals_against END,
    CASE WHEN team_id = home_team_id THEN goals_against ELSE goals_for END FROM team_match_stats";

fn exceptions(db: &Connection) {
    for table in ["player_match_stats", "team_match_stats"] {
        for (name, filter) in [
            ("rows", "1"),
            (
                "team_id_neither_home_nor_away",
                "team_id <> home_team_id AND team_id <> away_team_id",
            ),
            (
                "opponent_is_not_the_other_side",
                "opponent_team_id <> CASE WHEN team_id = home_team_id THEN away_team_id ELSE home_team_id END",
            ),
            ("home_equals_away", "home_team_id = away_team_id"),
        ] {
            eprintln!(
                "CHECK {table} {name}={}",
                one(db, &format!("SELECT COUNT(*) FROM {table} WHERE {filter}"))
            );
        }
    }
    eprintln!(
        "CHECK fixtures={} fixtures_whose_match_facts_differ_between_rows_of_either_table={}",
        one(
            db,
            &format!("SELECT COUNT(DISTINCT fixture_id) FROM ({MATCH_FACTS})")
        ),
        one(
            db,
            &format!(
                "SELECT COUNT(*) FROM (SELECT fixture_id FROM (SELECT DISTINCT * FROM ({MATCH_FACTS})) GROUP BY fixture_id HAVING COUNT(*) > 1)"
            )
        )
    );
    eprintln!(
        "CHECK fixtures_without_exactly_two_team_rows={} player_fixtures_without_team_rows={}",
        one(
            db,
            "SELECT COUNT(*) FROM (SELECT fixture_id FROM team_match_stats GROUP BY fixture_id HAVING COUNT(*) <> 2)"
        ),
        one(
            db,
            "SELECT COUNT(DISTINCT fixture_id) FROM player_match_stats WHERE fixture_id NOT IN (SELECT fixture_id FROM team_match_stats)"
        )
    );
}

/// Replace the two tables with the slim ones, in one transaction.
fn slim(db: &Connection) {
    let p = prefixed(PLAYER_NUMBERS, "p");
    let t = prefixed(TEAM_NUMBERS, "t");
    let player_columns =
        PLAYER_NUMBERS.replace(", rating", " INTEGER NOT NULL, rating REAL NOT NULL");
    let player_columns = player_columns.replacen(", ", " INTEGER NOT NULL, ", 11);
    let team_columns = format!(
        "{} INTEGER NOT NULL",
        TEAM_NUMBERS.replace(", ", " INTEGER NOT NULL, ")
    );
    db.execute_batch(&format!(
        "BEGIN;
         CREATE TABLE subject(id INTEGER PRIMARY KEY, text_id TEXT NOT NULL UNIQUE);
         INSERT INTO subject(text_id)
           SELECT home_team_id FROM team_match_stats UNION SELECT away_team_id FROM team_match_stats
           UNION SELECT home_team_id FROM player_match_stats UNION SELECT away_team_id FROM player_match_stats
           UNION SELECT player_id FROM player_match_stats;
         CREATE TABLE match_record(id INTEGER PRIMARY KEY, fixture_id TEXT NOT NULL UNIQUE, season INTEGER NOT NULL,
           matchday INTEGER NOT NULL, date TEXT NOT NULL, competition TEXT NOT NULL, home_team INTEGER NOT NULL,
           away_team INTEGER NOT NULL, home_goals INTEGER NOT NULL, away_goals INTEGER NOT NULL);
         INSERT INTO match_record(fixture_id, season, matchday, date, competition, home_team, away_team, home_goals, away_goals)
           SELECT f.fixture_id, f.season, f.matchday, f.date, f.competition, h.id, a.id, f.home_goals, f.away_goals
           FROM (SELECT * FROM ({MATCH_FACTS}) GROUP BY fixture_id) f
           JOIN subject h ON h.text_id = f.home_team_id JOIN subject a ON a.text_id = f.away_team_id
           ORDER BY f.date, f.fixture_id;
         CREATE TABLE player_match(match_id INTEGER NOT NULL, player INTEGER NOT NULL, side INTEGER NOT NULL,
           {player_columns}, PRIMARY KEY (match_id, player)) WITHOUT ROWID;
         INSERT INTO player_match SELECT m.id, s.id, CASE WHEN p.team_id = p.home_team_id THEN 0 ELSE 1 END, {p}
           FROM player_match_stats p JOIN match_record m ON m.fixture_id = p.fixture_id JOIN subject s ON s.text_id = p.player_id
           ORDER BY m.id, s.id;
         CREATE INDEX player_match_player ON player_match(player, match_id);
         CREATE TABLE team_match(match_id INTEGER NOT NULL, side INTEGER NOT NULL, {team_columns},
           PRIMARY KEY (match_id, side)) WITHOUT ROWID;
         INSERT INTO team_match SELECT m.id, CASE WHEN t.team_id = t.home_team_id THEN 0 ELSE 1 END, {t}
           FROM team_match_stats t JOIN match_record m ON m.fixture_id = t.fixture_id ORDER BY 1, 2;
         DROP TABLE player_match_stats;
         DROP TABLE team_match_stats;
         COMMIT;"
    ))
    .unwrap();
}

/// Views with the old names and column order, so the app's own loader reads the slim tables.
fn old_shape(db: &Connection) {
    let p = prefixed(PLAYER_NUMBERS, "p");
    let t = prefixed(TEAM_NUMBERS, "t");
    db.execute_batch(&format!(
        "CREATE TEMP VIEW player_match_stats AS SELECT m.fixture_id AS fixture_id, m.season AS season, m.matchday AS matchday,
           m.date AS date, m.competition AS competition, s.text_id AS player_id,
           CASE p.side WHEN 0 THEN h.text_id ELSE a.text_id END AS team_id,
           CASE p.side WHEN 0 THEN a.text_id ELSE h.text_id END AS opponent_team_id,
           h.text_id AS home_team_id, a.text_id AS away_team_id, m.home_goals AS home_goals, m.away_goals AS away_goals,
           {p}, m.id AS rowid
         FROM main.match_record m JOIN main.player_match p ON p.match_id = m.id JOIN main.subject s ON s.id = p.player
         JOIN main.subject h ON h.id = m.home_team JOIN main.subject a ON a.id = m.away_team;
         CREATE TEMP VIEW team_match_stats AS SELECT m.fixture_id AS fixture_id, m.season AS season, m.matchday AS matchday,
           m.date AS date, m.competition AS competition,
           CASE t.side WHEN 0 THEN h.text_id ELSE a.text_id END AS team_id,
           CASE t.side WHEN 0 THEN a.text_id ELSE h.text_id END AS opponent_team_id,
           h.text_id AS home_team_id, a.text_id AS away_team_id,
           CASE t.side WHEN 0 THEN m.home_goals ELSE m.away_goals END AS goals_for,
           CASE t.side WHEN 0 THEN m.away_goals ELSE m.home_goals END AS goals_against,
           {t}, m.id AS rowid
         FROM main.match_record m JOIN main.team_match t ON t.match_id = m.id
         JOIN main.subject h ON h.id = m.home_team JOIN main.subject a ON a.id = m.away_team;"
    ))
    .unwrap();
}

fn verify(slim_path: &Path, original: &Path) {
    let db = Connection::open(slim_path).unwrap();
    old_shape(&db);
    db.execute("ATTACH ?1 AS original", [original.to_str().unwrap()])
        .unwrap();
    for (table, numbers, head) in [
        (
            "player_match_stats",
            PLAYER_NUMBERS,
            "fixture_id, season, matchday, date, competition, player_id, team_id, opponent_team_id, home_team_id, away_team_id, home_goals, away_goals",
        ),
        (
            "team_match_stats",
            TEAM_NUMBERS,
            "fixture_id, season, matchday, date, competition, team_id, opponent_team_id, home_team_id, away_team_id, goals_for, goals_against",
        ),
    ] {
        let old = format!("SELECT {head}, {numbers} FROM original.{table}");
        let new = format!("SELECT {head}, {numbers} FROM temp.{table}");
        eprintln!(
            "VERIFY {table} original_rows={} rebuilt_rows={} original_except_rebuilt={} rebuilt_except_original={}",
            one(&db, &format!("SELECT COUNT(*) FROM ({old})")),
            one(&db, &format!("SELECT COUNT(*) FROM ({new})")),
            one(&db, &format!("SELECT COUNT(*) FROM ({old} EXCEPT {new})")),
            one(&db, &format!("SELECT COUNT(*) FROM ({new} EXCEPT {old})")),
        );
    }
}

/// Bytes of every file this process holds open under `dir`, deleted temporaries included.
fn open_bytes(dir: &Path) -> u64 {
    use std::os::unix::fs::MetadataExt;
    let mut seen = HashMap::new();
    for fd in std::fs::read_dir("/proc/self/fd").unwrap().flatten() {
        let Ok(target) = std::fs::read_link(fd.path()) else {
            continue;
        };
        if target.starts_with(dir)
            && let Ok(meta) = std::fs::metadata(fd.path())
        {
            seen.insert(meta.ino(), meta.len());
        }
    }
    seen.values().sum()
}

fn convert(path: &Path, label: &str) {
    let before = len(path);
    // The work folder: the file, its journal, and SQLITE_TMPDIR all sit under it.
    let dir = path.parent().unwrap().parent().unwrap().to_path_buf();
    let stop = AtomicBool::new(false);
    let peak = AtomicU64::new(before);
    std::thread::scope(|s| {
        s.spawn(|| {
            while !stop.load(Ordering::Relaxed) {
                peak.fetch_max(open_bytes(&dir), Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        });
        let db = Connection::open(path).unwrap();
        let t = Instant::now();
        slim(&db);
        let rewrite = ms(t);
        let unvacuumed = len(path);
        let t = Instant::now();
        db.execute_batch("VACUUM").unwrap();
        let vacuum = ms(t);
        stop.store(true, Ordering::Relaxed);
        let peak = peak.load(Ordering::Relaxed);
        eprintln!(
            "CONVERT {label} rewrite_ms={rewrite:.1} vacuum_ms={vacuum:.1} total_ms={:.1} bytes_before={before} bytes_after_rewrite={unvacuumed} bytes_after_vacuum={} peak_open_bytes={peak} extra_disk_over_original_MB={:.3}",
            rewrite + vacuum,
            len(path),
            mb(peak - before),
        );
    });
}

/// The stored competition text per fixture, taken from the file (the app's mapper is private).
fn competition_texts(db: &Connection) -> HashMap<String, String> {
    let mut stmt = db
        .prepare("SELECT DISTINCT fixture_id, competition FROM player_match_stats UNION SELECT DISTINCT fixture_id, competition FROM team_match_stats")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// The last season into the old tables with each statement prepared once.
fn insert_old(db: &Connection, new: &StatsState, comps: &HashMap<String, String>) {
    let tx = db.unchecked_transaction().unwrap();
    {
        let mut ps = tx.prepare(&format!("INSERT INTO player_match_stats (fixture_id, season, matchday, date, competition, player_id, team_id, opponent_team_id, home_team_id, away_team_id, home_goals, away_goals, {PLAYER_NUMBERS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25)")).unwrap();
        for r in &new.player_matches {
            ps.execute(params![
                r.fixture_id,
                r.season,
                r.matchday,
                r.date,
                comps[&r.fixture_id],
                r.player_id,
                r.team_id,
                r.opponent_team_id,
                r.home_team_id,
                r.away_team_id,
                r.home_goals,
                r.away_goals,
                r.minutes_played,
                r.goals,
                r.assists,
                r.shots,
                r.shots_on_target,
                r.passes_completed,
                r.passes_attempted,
                r.tackles_won,
                r.interceptions,
                r.fouls_committed,
                r.yellow_cards,
                r.red_cards,
                r.rating
            ])
            .unwrap();
        }
        let mut ts = tx.prepare(&format!("INSERT INTO team_match_stats (fixture_id, season, matchday, date, competition, team_id, opponent_team_id, home_team_id, away_team_id, goals_for, goals_against, {TEAM_NUMBERS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21)")).unwrap();
        for r in &new.team_matches {
            ts.execute(params![
                r.fixture_id,
                r.season,
                r.matchday,
                r.date,
                comps[&r.fixture_id],
                r.team_id,
                r.opponent_team_id,
                r.home_team_id,
                r.away_team_id,
                r.goals_for,
                r.goals_against,
                r.possession_pct,
                r.shots,
                r.shots_on_target,
                r.passes_completed,
                r.passes_attempted,
                r.tackles_won,
                r.interceptions,
                r.fouls_committed,
                r.yellow_cards,
                r.red_cards
            ])
            .unwrap();
        }
    }
    tx.commit().unwrap();
}

/// The last season into the slim tables, text ids resolved to integers inside the transaction.
fn insert_slim(db: &Connection, new: &StatsState, comps: &HashMap<String, String>) {
    let tx = db.unchecked_transaction().unwrap();
    {
        let mut subjects: HashMap<String, i64> = tx
            .prepare("SELECT text_id, id FROM subject")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let mut matches: HashMap<String, i64> = HashMap::new();
        let mut add_subject = tx
            .prepare("INSERT INTO subject(text_id) VALUES (?1)")
            .unwrap();
        let mut subject = |id: &str| -> i64 {
            if let Some(held) = subjects.get(id) {
                return *held;
            }
            let added = add_subject.insert([id]).unwrap();
            subjects.insert(id.to_string(), added);
            added
        };
        let mut add_match = tx.prepare("INSERT INTO match_record(fixture_id, season, matchday, date, competition, home_team, away_team, home_goals, away_goals) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)").unwrap();
        let mut ps = tx.prepare("INSERT INTO player_match VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)").unwrap();
        for r in &new.player_matches {
            let m = match matches.get(&r.fixture_id) {
                Some(m) => *m,
                None => {
                    let home = subject(&r.home_team_id);
                    let away = subject(&r.away_team_id);
                    let m = add_match
                        .insert(params![
                            r.fixture_id,
                            r.season,
                            r.matchday,
                            r.date,
                            comps[&r.fixture_id],
                            home,
                            away,
                            r.home_goals,
                            r.away_goals
                        ])
                        .unwrap();
                    matches.insert(r.fixture_id.clone(), m);
                    m
                }
            };
            let player = subject(&r.player_id);
            let side = i64::from(r.team_id != r.home_team_id);
            ps.execute(params![
                m,
                player,
                side,
                r.minutes_played,
                r.goals,
                r.assists,
                r.shots,
                r.shots_on_target,
                r.passes_completed,
                r.passes_attempted,
                r.tackles_won,
                r.interceptions,
                r.fouls_committed,
                r.yellow_cards,
                r.red_cards,
                r.rating
            ])
            .unwrap();
        }
        let mut ts = tx
            .prepare("INSERT INTO team_match VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)")
            .unwrap();
        for r in &new.team_matches {
            let m = match matches.get(&r.fixture_id) {
                Some(m) => *m,
                None => {
                    let home = subject(&r.home_team_id);
                    let away = subject(&r.away_team_id);
                    let at_home = r.team_id == r.home_team_id;
                    let (hg, ag) = if at_home {
                        (r.goals_for, r.goals_against)
                    } else {
                        (r.goals_against, r.goals_for)
                    };
                    let m = add_match
                        .insert(params![
                            r.fixture_id,
                            r.season,
                            r.matchday,
                            r.date,
                            comps[&r.fixture_id],
                            home,
                            away,
                            hg,
                            ag
                        ])
                        .unwrap();
                    matches.insert(r.fixture_id.clone(), m);
                    m
                }
            };
            let side = i64::from(r.team_id != r.home_team_id);
            ts.execute(params![
                m,
                side,
                r.possession_pct,
                r.shots,
                r.shots_on_target,
                r.passes_completed,
                r.passes_attempted,
                r.tackles_won,
                r.interceptions,
                r.fouls_committed,
                r.yellow_cards,
                r.red_cards
            ])
            .unwrap();
        }
    }
    tx.commit().unwrap();
}

fn sorted(mut s: StatsState) -> StatsState {
    s.player_matches
        .sort_by(|a, b| (&a.fixture_id, &a.player_id).cmp(&(&b.fixture_id, &b.player_id)));
    s.team_matches
        .sort_by(|a, b| (&a.fixture_id, &a.team_id).cmp(&(&b.fixture_id, &b.team_id)));
    s
}

#[test]
#[ignore = "measurement"]
fn slim_rows() {
    let original = root().join("season3.db");
    let work = root().join("work");
    let _ = std::fs::remove_dir_all(&work);
    for d in ["tmp", "conv", "base", "run"] {
        std::fs::create_dir_all(work.join(d)).unwrap();
    }
    exceptions(&Connection::open(&original).unwrap());

    let vacuumed = work.join("vacuumed.db");
    fresh_copy(&original, &vacuumed);
    let t = Instant::now();
    Connection::open(&vacuumed)
        .unwrap()
        .execute_batch("VACUUM")
        .unwrap();
    eprintln!("VACUUM_ORIGINAL ms={:.1}", ms(t));

    let slimmed = work.join("conv/slim.db");
    fresh_copy(&original, &slimmed);
    convert(&slimmed, "season3");
    verify(&slimmed, &original);
    for (name, path) in [
        ("original", &original),
        ("vacuumed_original", &vacuumed),
        ("slim", &slimmed),
    ] {
        eprintln!("FILE {name} bytes={} MB={:.3}", len(path), mb(len(path)));
    }
    sizes("vacuumed_original", &vacuumed);
    sizes("slim", &slimmed);
    let db = Connection::open(&slimmed).unwrap();
    let mut stmt = db
        .prepare("SELECT name, SUM(pgsize) FROM dbstat WHERE name IN ('subject','match_record','player_match','player_match_player','team_match') OR name LIKE 'sqlite_autoindex_subject%' OR name LIKE 'sqlite_autoindex_match%' GROUP BY name")
        .unwrap();
    for row in stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .unwrap()
    {
        let (name, bytes) = row.unwrap();
        eprintln!(
            "SLIM_OBJECT {name} bytes={bytes} MB={:.3}",
            mb(bytes as u64)
        );
    }
    drop(stmt);
    drop(db);

    // Insert the last season on a file already holding the earlier ones.
    let full =
        GamePersistenceReader::read_stats_state(&GameDatabase::open(&vacuumed).unwrap()).unwrap();
    let (p_held, t_held) = (number("PLAYER_EARLIER"), number("TEAM_EARLIER"));
    let new = StatsState {
        player_matches: full.player_matches[p_held..].to_vec(),
        team_matches: full.team_matches[t_held..].to_vec(),
    };
    let comps = competition_texts(&Connection::open(&original).unwrap());
    let base_old = work.join("base/old.db");
    fresh_copy(&original, &base_old);
    let db = Connection::open(&base_old).unwrap();
    db.execute(
        "DELETE FROM player_match_stats WHERE rowid > ?1",
        [p_held as i64],
    )
    .unwrap();
    db.execute(
        "DELETE FROM team_match_stats WHERE rowid > ?1",
        [t_held as i64],
    )
    .unwrap();
    db.execute_batch("VACUUM").unwrap();
    drop(db);
    let base_slim = work.join("base/slim.db");
    fresh_copy(&base_old, &base_slim);
    let db = Connection::open(&base_slim).unwrap();
    slim(&db);
    db.execute_batch("VACUUM").unwrap();
    drop(db);
    eprintln!(
        "INSERT_SETUP earlier_player_rows={p_held} earlier_team_rows={t_held} new_player_rows={} new_team_rows={}",
        new.player_matches.len(),
        new.team_matches.len()
    );
    let run = work.join("run/run.db");
    for repeat in 1..=3 {
        fresh_copy(&base_old, &run);
        let db = GameDatabase::open(&run).unwrap();
        let t = Instant::now();
        GamePersistenceWriter::write_stats_state(&db, &full).unwrap();
        eprintln!("INSERT old_as_the_app_does repeat={repeat} ms={:.1}", ms(t));
        assert_eq!(
            one(db.conn(), "SELECT COUNT(*) FROM player_match_stats") as usize,
            full.player_matches.len()
        );
        drop(db);
        fresh_copy(&base_old, &run);
        let db = Connection::open(&run).unwrap();
        let t = Instant::now();
        insert_old(&db, &new, &comps);
        eprintln!("INSERT old_prepared_once repeat={repeat} ms={:.1}", ms(t));
        drop(db);
        fresh_copy(&base_slim, &run);
        let db = Connection::open(&run).unwrap();
        let t = Instant::now();
        insert_slim(&db, &new, &comps);
        eprintln!("INSERT slim_prepared_once repeat={repeat} ms={:.1}", ms(t));
        assert_eq!(
            one(&db, "SELECT COUNT(*) FROM player_match") as usize,
            full.player_matches.len()
        );
        assert_eq!(
            one(&db, "SELECT COUNT(*) FROM team_match") as usize,
            full.team_matches.len()
        );
    }

    for repeat in 1..=3 {
        for (name, path) in [
            ("original", &original),
            ("vacuumed_original", &vacuumed),
            ("slim", &slimmed),
        ] {
            let t = Instant::now();
            compute_checksum(path).unwrap();
            eprintln!("CHECKSUM_FILE {name} repeat={repeat} ms={:.1}", ms(t));
        }
    }

    let expected = sorted(full);
    for repeat in 1..=3 {
        for (name, path) in [
            ("old_original", &original),
            ("old_vacuumed", &vacuumed),
            ("slim", &slimmed),
        ] {
            let db = Connection::open(path).unwrap();
            if name == "slim" {
                old_shape(&db);
            }
            let t = Instant::now();
            let loaded = load_stats_state(&db).unwrap();
            eprintln!(
                "LOAD {name} repeat={repeat} ms={:.1} player_rows={} team_rows={}",
                ms(t),
                loaded.player_matches.len(),
                loaded.team_matches.len()
            );
            let loaded = sorted(loaded);
            eprintln!(
                "LOAD_CHECK {name} identical_to_original_once_sorted={}",
                loaded.player_matches == expected.player_matches
                    && loaded.team_matches == expected.team_matches
            );
        }
    }
}

fn peak_kb() -> String {
    std::fs::read_to_string("/proc/self/status")
        .unwrap()
        .lines()
        .find(|l| l.starts_with("VmHWM"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .to_string()
}

/// One hash in one process, so that the peak belongs to it.
#[test]
#[ignore = "measurement"]
fn checksum_read() {
    let path = root().join("season3.db");
    let variant = std::env::var("VARIANT").unwrap();
    let before = peak_kb();
    let t = Instant::now();
    let digest = if variant == "whole" {
        compute_checksum(&path).unwrap()
    } else {
        let mut file = std::fs::File::open(&path).unwrap();
        let mut buffer = vec![0u8; 1 << 20];
        let mut hasher = Sha256::new();
        loop {
            let n = file.read(&mut buffer).unwrap();
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    eprintln!(
        "DIGEST variant={variant} ms={:.1} peak_rss_kb_before={before} peak_rss_kb_after={} sha256={digest}",
        ms(t),
        peak_kb()
    );
}

/// The slim load without per-row joins: integer rows, ids resolved in memory.
#[test]
#[ignore = "measurement"]
fn slim_load_direct() {
    use domain::league::FixtureCompetition;
    use domain::stats::{PlayerMatchStatsRecord, TeamMatchStatsRecord};
    let original = Connection::open(root().join("season3.db")).unwrap();
    let expected = sorted(load_stats_state(&original).unwrap());
    let competitions: HashMap<String, FixtureCompetition> = expected
        .team_matches
        .iter()
        .map(|r| (r.fixture_id.clone(), r.competition.clone()))
        .collect();
    let path = root().join("work/conv/slim.db");
    {
        let db = Connection::open(&path).unwrap();
        old_shape(&db);
        for table in ["player_match_stats", "team_match_stats"] {
            let mut plan = db
                .prepare(&format!(
                    "EXPLAIN QUERY PLAN SELECT * FROM {table} ORDER BY rowid"
                ))
                .unwrap();
            for line in plan.query_map([], |r| r.get::<_, String>(3)).unwrap() {
                eprintln!("PLAN view {table}: {}", line.unwrap());
            }
        }
    }
    struct Match {
        fixture: String,
        season: u32,
        matchday: u32,
        date: String,
        competition: FixtureCompetition,
        teams: [String; 2],
        goals: [u8; 2],
    }
    for repeat in 1..=3 {
        let db = Connection::open(&path).unwrap();
        let t = Instant::now();
        let subjects: HashMap<i64, String> = db
            .prepare("SELECT id, text_id FROM subject")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let matches: HashMap<i64, Match> = db
            .prepare("SELECT id, fixture_id, season, matchday, date, home_team, away_team, home_goals, away_goals FROM match_record")
            .unwrap()
            .query_map([], |r| {
                let fixture: String = r.get(1)?;
                Ok((
                    r.get(0)?,
                    Match {
                        season: r.get(2)?,
                        matchday: r.get(3)?,
                        date: r.get(4)?,
                        competition: competitions[&fixture].clone(),
                        teams: [subjects[&r.get(5)?].clone(), subjects[&r.get(6)?].clone()],
                        goals: [r.get(7)?, r.get(8)?],
                        fixture,
                    },
                ))
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let player_matches: Vec<PlayerMatchStatsRecord> = db
            .prepare(&format!(
                "SELECT match_id, player, side, {PLAYER_NUMBERS} FROM player_match"
            ))
            .unwrap()
            .query_map([], |r| {
                let m = &matches[&r.get(0)?];
                let side: usize = r.get(2)?;
                Ok(PlayerMatchStatsRecord {
                    fixture_id: m.fixture.clone(),
                    season: m.season,
                    matchday: m.matchday,
                    date: m.date.clone(),
                    competition: m.competition.clone(),
                    player_id: subjects[&r.get(1)?].clone(),
                    team_id: m.teams[side].clone(),
                    opponent_team_id: m.teams[1 - side].clone(),
                    home_team_id: m.teams[0].clone(),
                    away_team_id: m.teams[1].clone(),
                    home_goals: m.goals[0],
                    away_goals: m.goals[1],
                    minutes_played: r.get(3)?,
                    goals: r.get(4)?,
                    assists: r.get(5)?,
                    shots: r.get(6)?,
                    shots_on_target: r.get(7)?,
                    passes_completed: r.get(8)?,
                    passes_attempted: r.get(9)?,
                    tackles_won: r.get(10)?,
                    interceptions: r.get(11)?,
                    fouls_committed: r.get(12)?,
                    yellow_cards: r.get(13)?,
                    red_cards: r.get(14)?,
                    rating: r.get(15)?,
                })
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let team_matches: Vec<TeamMatchStatsRecord> = db
            .prepare(&format!(
                "SELECT match_id, side, {TEAM_NUMBERS} FROM team_match"
            ))
            .unwrap()
            .query_map([], |r| {
                let m = &matches[&r.get(0)?];
                let side: usize = r.get(1)?;
                Ok(TeamMatchStatsRecord {
                    fixture_id: m.fixture.clone(),
                    season: m.season,
                    matchday: m.matchday,
                    date: m.date.clone(),
                    competition: m.competition.clone(),
                    team_id: m.teams[side].clone(),
                    opponent_team_id: m.teams[1 - side].clone(),
                    home_team_id: m.teams[0].clone(),
                    away_team_id: m.teams[1].clone(),
                    goals_for: m.goals[side],
                    goals_against: m.goals[1 - side],
                    possession_pct: r.get(2)?,
                    shots: r.get(3)?,
                    shots_on_target: r.get(4)?,
                    passes_completed: r.get(5)?,
                    passes_attempted: r.get(6)?,
                    tackles_won: r.get(7)?,
                    interceptions: r.get(8)?,
                    fouls_committed: r.get(9)?,
                    yellow_cards: r.get(10)?,
                    red_cards: r.get(11)?,
                })
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let took = ms(t);
        let loaded = sorted(StatsState {
            player_matches,
            team_matches,
        });
        eprintln!(
            "LOAD slim_direct repeat={repeat} ms={took:.1} player_rows={} team_rows={} identical_to_original_once_sorted={}",
            loaded.player_matches.len(),
            loaded.team_matches.len(),
            loaded.player_matches == expected.player_matches
                && loaded.team_matches == expected.team_matches
        );
    }
}
