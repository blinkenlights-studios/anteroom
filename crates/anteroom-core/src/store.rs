//! Single-writer desktop ports. Each SQLite call is a separate connection.
//! Use stdin so neither source text nor operation data appears in argv.
use crate::{Error, Result, V, check, obj, parse, require};
use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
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
    pub(crate) db: PathBuf,
}
pub(crate) fn q(text: &str) -> String {
    // Hex avoids SQL quoting, shell dot commands and embedded line breaks.
    use std::fmt::Write;
    let mut sql = String::from("CAST(X'");
    for b in text.as_bytes() {
        write!(sql, "{b:02x}").unwrap();
    }
    sql.push_str("' AS TEXT)");
    sql
}
impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let this = Self {
            db: dir.join("core.db"),
        };
        this.sql("CREATE TABLE IF NOT EXISTS events(owner TEXT, seq INTEGER, id TEXT, raw TEXT, PRIMARY KEY(owner,seq), UNIQUE(owner,id));
        CREATE TABLE IF NOT EXISTS state(k TEXT PRIMARY KEY, raw TEXT);
        CREATE TABLE IF NOT EXISTS asks(id TEXT PRIMARY KEY, raw TEXT, answer TEXT);")?;
        Ok(this)
    }
    pub(crate) fn sql(&self, stmt: &str) -> Result<Vec<V>> {
        let mut child = Command::new("sqlite3")
            .args(["-batch", "-bail", "-init", "/dev/null"])
            .arg(&self.db)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let input = child.stdin.take().unwrap();
        let write = writeln!(&input, ".timeout 3000\nPRAGMA synchronous=FULL;\n{stmt}");
        drop(input);
        let out = child.wait_with_output()?;
        write?;
        require(out.status.success(), "storage failure")?;
        std::str::from_utf8(&out.stdout)
            .map_err(|_| Error("storage failure"))?
            .lines()
            .map(parse)
            .collect()
    }
    pub fn get(&self, k: &str) -> Result<V> {
        Ok(self
            .sql(&format!("SELECT raw FROM state WHERE k={};", q(k)))?
            .pop()
            .unwrap_or_default())
    }
    pub fn put(&self, k: &str, v: &V) -> Result<()> {
        self.sql(&Self::set(k, v))?;
        Ok(())
    }
    pub(crate) fn set(k: &str, v: &V) -> String {
        format!(
            "INSERT OR REPLACE INTO state VALUES({},{});",
            q(k),
            q(&v.to_string())
        )
    }
    pub fn stored_ask(&self, id: &str) -> Result<V> {
        self.sql(&format!("SELECT raw FROM asks WHERE id={};", q(id)))?
            .pop()
            .ok_or(Error("refused"))
    }
    pub fn winner(&self, id: &str) -> Result<V> {
        Ok(self
            .sql(&format!(
                "SELECT json_quote(answer) FROM asks WHERE id={};",
                q(id)
            ))?
            .pop()
            .unwrap_or_default())
    }
    pub fn stale(&self, owner: &str) -> Result<bool> {
        Ok(self.get(&format!("gap/{owner}"))?.yes())
    }
    pub(crate) fn insert(event: &V) -> String {
        format!(
            "INSERT INTO events VALUES({},{},{},{});",
            q(event["owner"].s()),
            event["ownerSequence"].n(),
            q(event["id"].s()),
            q(&event.to_string())
        )
    }
    fn commit(&self, stmt: &str, fail: &str) -> Result<()> {
        require(matches!(fail, "" | BEFORE | AFTER), "unsupported failpoint")?;
        // EOF with an open transaction rolls it back.
        let end = if fail == BEFORE { "" } else { "COMMIT;" };
        self.sql(&format!("BEGIN IMMEDIATE;{stmt}{end}"))?;
        require(fail.is_empty(), "crash")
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
        self.commit(&Self::insert(e), fail)
    }
    fn events(&self, owner: &str) -> Result<Vec<V>> {
        self.sql(&format!(
            "SELECT raw FROM events WHERE owner={} ORDER BY seq;",
            q(owner)
        ))
    }
    fn snapshot(&self, v: &V, fail: &str) -> Result<()> {
        check("snapshot", v)?;
        self.commit(&Self::set("snapshot", v), fail)
    }
}
impl AskStore for Store {
    fn open_ask(&self, a: &V) -> Result<()> {
        check("ask", a)?;
        self.sql(&format!(
            "INSERT INTO asks VALUES({},{},NULL);",
            q(a["id"].s()),
            q(&a.to_string())
        ))?;
        Ok(())
    }
    fn answer(&self, id: &str, choice: &str, now: &str) -> Result<()> {
        let a = self.stored_ask(id)?;
        require(crate::wire::current(&a["expiresAt"], now)?, "expired")?;
        require(
            a["options"].list().iter().any(|o| o["id"].s() == choice),
            "refused",
        )?;
        let changed = self.sql(&format!(
            "UPDATE asks SET answer={} WHERE id={} AND answer IS NULL;SELECT changes();",
            q(choice),
            q(id)
        ))?;
        require(changed == [V::Int(1)], "already answered")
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
