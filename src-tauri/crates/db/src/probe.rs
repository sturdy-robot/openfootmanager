//! Throwaway timers for the save-cost measurement. Never merged.
use std::cell::{Cell, RefCell};
use std::time::Instant;

#[derive(Default, Clone, Copy)]
pub struct Stat {
    pub nanos: u128,
    pub json: u128,
    pub sql: u128,
    pub changes: i64,
}

thread_local! {
    static PARTS: RefCell<Vec<(&'static str, Stat)>> = const { RefCell::new(Vec::new()) };
    static CURRENT: Cell<&'static str> = const { Cell::new("") };
}

fn with(name: &'static str, f: impl FnOnce(&mut Stat)) {
    PARTS.with_borrow_mut(|parts| {
        let at = match parts.iter().position(|(n, _)| *n == name) {
            Some(at) => at,
            None => {
                parts.push((name, Stat::default()));
                parts.len() - 1
            }
        };
        f(&mut parts[at].1)
    })
}

fn total_changes(conn: &rusqlite::Connection) -> i64 {
    conn.query_row("SELECT total_changes()", [], |r| r.get(0))
        .unwrap_or(0)
}

/// Times from construction to drop. Parts never nest.
pub struct Part<'c> {
    name: &'static str,
    started: Instant,
    conn: Option<(&'c rusqlite::Connection, i64)>,
}

impl<'c> Part<'c> {
    pub fn new(name: &'static str) -> Self {
        CURRENT.set(name);
        Part {
            name,
            started: Instant::now(),
            conn: None,
        }
    }
    pub fn rows(name: &'static str, conn: &'c rusqlite::Connection) -> Self {
        let before = total_changes(conn);
        CURRENT.set(name);
        Part {
            name,
            started: Instant::now(),
            conn: Some((conn, before)),
        }
    }
}

impl Drop for Part<'_> {
    fn drop(&mut self) {
        let nanos = self.started.elapsed().as_nanos();
        let changes = self.conn.map_or(0, |(c, before)| total_changes(c) - before);
        with(self.name, |s| {
            s.nanos += nanos;
            s.changes += changes;
        });
        CURRENT.set("");
    }
}

pub fn part<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    let _p = Part::new(name);
    f()
}

pub fn json<T>(f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let out = f();
    let n = t.elapsed().as_nanos();
    with(CURRENT.get(), |s| s.json += n);
    out
}

pub fn sql<T>(f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let out = f();
    let n = t.elapsed().as_nanos();
    with(CURRENT.get(), |s| s.sql += n);
    out
}

pub fn sql_since(t: Instant) {
    let n = t.elapsed().as_nanos();
    with(CURRENT.get(), |s| s.sql += n);
}

pub fn take() -> Vec<(&'static str, Stat)> {
    PARTS.with_borrow_mut(std::mem::take)
}

pub mod serde_json {
    pub use ::serde_json::*;
    pub fn to_string<T: ?Sized + serde::Serialize>(value: &T) -> ::serde_json::Result<String> {
        super::json(|| ::serde_json::to_string(value))
    }
}

pub trait TimedConn {
    fn timed_execute<P: rusqlite::Params>(&self, q: &str, p: P) -> rusqlite::Result<usize>;
    fn timed_execute_batch(&self, q: &str) -> rusqlite::Result<()>;
}
impl TimedConn for rusqlite::Connection {
    fn timed_execute<P: rusqlite::Params>(&self, q: &str, p: P) -> rusqlite::Result<usize> {
        sql(|| self.execute(q, p))
    }
    fn timed_execute_batch(&self, q: &str) -> rusqlite::Result<()> {
        sql(|| self.execute_batch(q))
    }
}
pub trait TimedStmt {
    fn timed_execute<P: rusqlite::Params>(&mut self, p: P) -> rusqlite::Result<usize>;
}
impl TimedStmt for rusqlite::Statement<'_> {
    fn timed_execute<P: rusqlite::Params>(&mut self, p: P) -> rusqlite::Result<usize> {
        sql(|| self.execute(p))
    }
}
