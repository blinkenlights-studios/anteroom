//! Single-writer desktop ports. One connection per store, explicit write transactions.
use crate::{Error, Result, V, check, obj, parse, require};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};

pub const BEFORE: &str = "before-commit";
pub const AFTER: &str = "after-commit-before-ack";
pub const LAUNCH: &str = "after-launch-before-receipt";

pub trait Journal {
    fn append(&self, event: &V, fail: &str) -> Result<()>;
    fn events(&self, owner: &str) -> Result<Vec<V>>;
    fn snapshot(&self, snapshot: &V, fail: &str) -> Result<()>;
}
pub trait AskStore {
    fn open_ask(&self, ask: &V) -> Result<()>;
    fn answer(&self, id: &str, choice: &str, now: &str) -> Result<()>;
}
pub trait Mailbox {
    fn record(&self, op: &V, fail: &str) -> Result<()>;
    fn wake(&mut self, id: &str, fail: &str) -> Result<()>;
    fn reconcile(&self, id: &str) -> Result<V>;
}

pub struct Store {
    conn: Connection,
}
impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self("storage failure")
    }
}
impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let conn = Connection::open(dir.join("core.db"))?;
        conn.busy_timeout(Duration::from_secs(3))?;
        conn.execute_batch("PRAGMA synchronous=FULL;
        CREATE TABLE IF NOT EXISTS events(owner TEXT, seq INTEGER, id TEXT, raw TEXT, PRIMARY KEY(owner,seq), UNIQUE(owner,id));
        CREATE TABLE IF NOT EXISTS state(k TEXT PRIMARY KEY, raw TEXT);
        CREATE TABLE IF NOT EXISTS grants(k TEXT,raw TEXT);
        CREATE TABLE IF NOT EXISTS asks(id TEXT PRIMARY KEY, raw TEXT, answer TEXT);")?;
        Ok(Self { conn })
    }
    // All statements on this connection participate until commit or drop.
    pub(crate) fn begin(&self) -> Result<Transaction<'_>> {
        Ok(Transaction::new_unchecked(
            &self.conn,
            TransactionBehavior::Immediate,
        )?)
    }
    pub(crate) fn readers(&self) -> Result<Vec<String>> {
        let mut query = self
            .conn
            .prepare("SELECT substr(k,8) FROM state WHERE k GLOB 'reader/*'")?;
        Ok(query
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }
    pub fn get(&self, k: &str) -> Result<V> {
        let value: Option<String> = self
            .conn
            .query_row("SELECT raw FROM state WHERE k=?", [k], |r| r.get(0))
            .optional()?;
        value.as_deref().map_or(Ok(V::Null), parse)
    }
    pub fn put(&self, k: &str, v: &V) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO state VALUES(?,?)",
            params![k, v.to_string()],
        )?;
        Ok(())
    }
    pub fn stored_ask(&self, id: &str) -> Result<V> {
        let value: String = self
            .conn
            .query_row("SELECT raw FROM asks WHERE id=?", [id], |r| r.get(0))
            .optional()?
            .ok_or(Error("refused"))?;
        parse(&value)
    }
    pub fn winner(&self, id: &str) -> Result<V> {
        let value: Option<String> = self
            .conn
            .query_row("SELECT answer FROM asks WHERE id=?", [id], |r| r.get(0))
            .optional()?
            .flatten();
        Ok(value.map(V::Text).unwrap_or_default())
    }
    pub fn stale(&self, owner: &str) -> Result<bool> {
        Ok(self.get(&format!("gap/{owner}"))?.yes())
    }
    pub(crate) fn insert(&self, event: &V) -> Result<()> {
        self.conn.execute(
            "INSERT INTO events VALUES(?,?,?,?)",
            params![
                event["owner"].s(),
                event["ownerSequence"].n(),
                event["id"].s(),
                event.to_string()
            ],
        )?;
        Ok(())
    }
    pub(crate) fn claim(&self, id: &str, choice: &str) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE asks SET answer=? WHERE id=? AND answer IS NULL",
            [choice, id],
        )?;
        require(changed == 1, "already answered")
    }
    fn commit(&self, fail: &str, write: impl FnOnce() -> Result<()>) -> Result<()> {
        require(matches!(fail, "" | BEFORE | AFTER), "unsupported failpoint")?;
        let tx = self.begin()?;
        write()?;
        require(fail != BEFORE, "crash")?;
        tx.commit()?;
        require(fail != AFTER, "crash")
    }
}
impl Journal for Store {
    fn append(&self, e: &V, fail: &str) -> Result<()> {
        let owner = e["owner"].s();
        let stale = || {
            self.put(&format!("gap/{owner}"), &true.into())?;
            Err(Error("stale"))
        };
        if check("event", e).is_err() || self.stale(owner)? {
            return stale();
        }
        let seq = e["ownerSequence"].n();
        let rows = self.events(owner)?;
        if rows.iter().any(|r| r == e) {
            return Ok(());
        }
        if seq != rows.len() as i64 + 1 || rows.iter().any(|r| r["id"] == e["id"]) {
            return stale();
        }
        self.commit(fail, || self.insert(e))
    }
    fn events(&self, owner: &str) -> Result<Vec<V>> {
        let mut query = self
            .conn
            .prepare("SELECT raw FROM events WHERE owner=? ORDER BY seq")?;
        query
            .query_map([owner], |r| r.get::<_, String>(0))?
            .map(|row| parse(&row?))
            .collect()
    }
    fn snapshot(&self, v: &V, fail: &str) -> Result<()> {
        check("snapshot", v)?;
        self.commit(fail, || self.put("snapshot", v))
    }
}
impl AskStore for Store {
    fn open_ask(&self, a: &V) -> Result<()> {
        check("ask", a)?;
        self.conn.execute(
            "INSERT INTO asks VALUES(?,?,NULL)",
            params![a["id"].s(), a.to_string()],
        )?;
        Ok(())
    }
    fn answer(&self, id: &str, choice: &str, now: &str) -> Result<()> {
        let a = self.stored_ask(id)?;
        require(crate::wire::current(&a["expiresAt"], now)?, "expired")?;
        require(
            a["options"].list().iter().any(|o| o["id"].s() == choice),
            "refused",
        )?;
        self.claim(id, choice)
    }
}

pub fn persist(path: &Path, value: &V, fail: &str) -> Result<()> {
    require(matches!(fail, "" | BEFORE | AFTER), "unsupported failpoint")?;
    let tmp = path.with_extension("tmp");
    let mut file = File::create(&tmp)?;
    write!(file, "{value}")?;
    file.sync_all()?;
    require(fail != BEFORE, "crash")?;
    fs::rename(tmp, path)?;
    File::open(path.parent().ok_or(Error("storage failure"))?)?.sync_all()?;
    require(fail != AFTER, "crash")
}
pub struct FileMailbox {
    dir: PathBuf,
    pub wakes: usize,
}
impl FileMailbox {
    pub fn open(dir: &Path) -> Result<Self> {
        let dir = dir.join("mailbox");
        fs::create_dir_all(&dir)?;
        Ok(Self { dir, wakes: 0 })
    }
    fn path(&self, id: &str) -> Result<PathBuf> {
        Ok(self.dir.join(V::from(id).hash()?))
    }
    pub fn read(&self, id: &str) -> Result<V> {
        let state = parse(&fs::read_to_string(self.path(id)?)?)?;
        require(state["record"]["id"].s() == id, "refused")?;
        check("operation", &state["record"])?;
        Ok(state)
    }
    pub fn launch(&self, id: &str) -> Result<bool> {
        let state = self.read(id)?;
        if state["launched"].yes() {
            return Ok(false);
        }
        persist(&self.path(id)?, &state.with("launched", true), "")?;
        Ok(true)
    }
    pub fn receipt(&self, id: &str, proof: &V) -> Result<()> {
        check("delivery-level", proof)?;
        let state = self.read(id)?;
        require(state["launched"].yes(), "refused")?;
        persist(&self.path(id)?, &state.with("receipt", proof), "")
    }
}
impl Mailbox for FileMailbox {
    fn record(&self, op: &V, fail: &str) -> Result<()> {
        check("operation", op)?;
        let id = op["id"].s();
        let path = self.path(id)?;
        if path.try_exists()? {
            return require(&self.read(id)?["record"] == op, "refused");
        }
        persist(&path, &obj!("record"=>op,"launched"=>false), fail)
    }
    fn wake(&mut self, id: &str, fail: &str) -> Result<()> {
        require(matches!(fail, "" | LAUNCH), "unsupported failpoint")?;
        if self.launch(id)? {
            self.wakes += 1;
            require(fail != LAUNCH, "crash")?;
        }
        Ok(())
    }
    fn reconcile(&self, id: &str) -> Result<V> {
        let state = self.read(id)?;
        if state.has("receipt") {
            return Ok(state["receipt"].clone());
        }
        require(!state["launched"].yes(), "unknown")?;
        Ok(state["record"].clone())
    }
}

impl FileMailbox {
    pub fn path_exists(&self, id: &str) -> Result<bool> {
        Ok(self.path(id)?.try_exists()?)
    }
}
