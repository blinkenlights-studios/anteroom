#![forbid(unsafe_code)]
//! Desktop-only fixture peer. Each channel has one fixed role and one connection.
use anteroom_core::{
    delivery::{Route, proof},
    policy::Peer,
    store::Store,
    *,
};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    os::unix::{
        fs::DirBuilderExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    process::{Child, Command},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub const NOW: &str = "2029-01-01T00:00:00Z";
pub const SOURCE: &str = "source-1";
const CHANNELS: [&str; 6] = [
    "admin",
    "intake",
    "read",
    "decision",
    "replica",
    "other-screen",
];
const LIMIT: usize = 1024 * 1024;
pub fn read_frame(mut r: impl Read) -> Result<V> {
    let mut size = [0; 4];
    r.read_exact(&mut size)?;
    let n = u32::from_be_bytes(size) as usize;
    require((1..=LIMIT).contains(&n), "refused")?;
    let mut bytes = vec![0; n];
    r.read_exact(&mut bytes)?;
    parse(std::str::from_utf8(&bytes).map_err(|_| Error("refused"))?)
}
pub fn write_frame(mut w: impl Write, v: &V) -> Result<()> {
    let data = v.to_string();
    require(data.len() <= LIMIT, "refused")?;
    w.write_all(&(data.len() as u32).to_be_bytes())?;
    w.write_all(data.as_bytes())?;
    Ok(())
}
pub struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> Result<Self> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "anteroom-run-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::DirBuilder::new().mode(0o700).create(&root)?;
        Ok(Self(root))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
pub struct Client {
    child: Child,
    links: BTreeMap<&'static str, UnixStream>,
}
impl Drop for Client {
    fn drop(&mut self) {
        self.links.clear();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Client {
    pub fn start(exe: &Path, dir: &Path, owner: &str) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let address = dir.join("peers");
        let socket = UnixListener::bind(&address)?;
        socket.set_nonblocking(true)?;
        let child = Command::new(exe)
            .arg("serve")
            .arg("--dir")
            .arg(dir)
            .arg("--owner")
            .arg(owner)
            .spawn()?;
        let mut client = Self {
            child,
            links: BTreeMap::new(),
        };
        let start = Instant::now();
        for role in CHANNELS {
            loop {
                match socket.accept() {
                    Ok((stream, _)) => {
                        // macOS inherits the listener's nonblocking mode on accept.
                        stream.set_nonblocking(false)?;
                        stream.set_read_timeout(Some(Duration::from_secs(8)))?;
                        stream.set_write_timeout(Some(Duration::from_secs(8)))?;
                        client.links.insert(role, stream);
                        break;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        require(
                            start.elapsed() < Duration::from_secs(8)
                                && client.child.try_wait()?.is_none(),
                            "owner offline",
                        )?;
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(e) => return Err(e.into()),
                }
            }
        }
        fs::remove_file(&address)?;
        Ok(client)
    }
    pub fn call(&self, role: &str, msg: &V) -> Result<V> {
        let link = self.links.get(role).ok_or(Error("refused"))?;
        write_frame(link, msg)?;
        let answer = read_frame(link)?;
        if answer.has("ok") {
            return Ok(answer["ok"].clone());
        }
        let reason = answer["error"].s();
        let known = [
            "stale",
            "already answered",
            "owner offline",
            "contested",
            "queued offline",
            "unknown",
            "expired",
            "superseded",
            "refused",
            "storage failure",
        ];
        Err(Error(
            known
                .into_iter()
                .find(|s| *s == reason)
                .unwrap_or("peer failure"),
        ))
    }
    pub fn hook(&self) -> Result<V> {
        read_frame(&self.links["intake"])
    }
    pub fn stop(&mut self) -> Result<()> {
        self.child.kill()?;
        self.child.wait()?;
        Ok(())
    }
    pub fn crashed(&mut self) -> Result<bool> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            if let Some(status) = self.child.try_wait()? {
                return Ok(status.code() == Some(77));
            }
            thread::sleep(Duration::from_millis(5));
        }
        Ok(false)
    }
}
pub fn example(name: &str) -> Result<V> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../primitives/examples")
        .join(format!("{name}.json"));
    parse(&fs::read_to_string(file)?)
}
pub fn transport(device: &str, purpose: &str, payload: V) -> V {
    obj!("version"=>1,"messageId"=>"request","deviceId"=>device,"grantId"=>format!("{purpose}/{SOURCE}"),
        "action"=>if purpose=="read"{"read"}else{"change"},"mode"=>if purpose=="read"{"read-only"}else{"control"},
        "role"=>if device=="peer"{"core-to-core"}else{"screen-to-core"},"revocationChecked"=>true,"stale"=>false,"transportKind"=>"remote","payload"=>payload)
}

fn configure(core: &Core) -> Result<()> {
    check("actor", &example("actor")?)?;
    if core.owner == "core-1" {
        core.enroll(SOURCE, &example("source")?.with("runMode", "fixture"))?;
        core.register_adapter(Peer::Admin,&example("adapter")?.with("runMode","fixture").with("sendRoutes",
            vec![obj!("preconditions"=>vec![V::from("reviewed")],"maxDeliveryLevel"=>"picked up")]))?;
    }
    for id in ["device-1", "device-2", "peer"] {
        core.register(
            Peer::Admin,
            &example("device")?
                .with("id", id)
                .with("mode", if id == "peer" { "read-only" } else { "control" }),
        )?;
        for p in ["read", "decide", "reply"] {
            if id == "peer" && p != "read" {
                continue;
            }
            core.grant(
                Peer::Admin,
                id,
                p,
                &example("grant-and-policy")?
                    .with("target", SOURCE)
                    .with("destination", &*core.owner)
                    .with("action", if p == "read" { "read" } else { "change" }),
            )?;
        }
    }
    core.breaker(Peer::Admin, false)
}

struct FixtureRoute {
    source: Store,
    bridge: UnixStream,
    crash: bool,
}
impl Route for FixtureRoute {
    fn ceiling(&self) -> &str {
        "picked up"
    }
    fn verify(&self, op: &V) -> Result<()> {
        let card = self.source.get("current")?;
        if card != V::Null && op["action"].s() != "approval decision" {
            let ask = &card["ask"];
            let current = obj!("key"=>key(&op["target"]),"owner"=>&ask["owner"],
                "ask"=>ask.clone().without("returnPath"),"render"=>adapters::render(&card));
            require(
                current.hash()?.as_str() == op["sourceContext"]["canonicalHash"].s()
                    && card["occurrence"] == op["target"]["occurrence"]
                    && card["ask"]["id"] == op["sourceContext"]["offer"]
                    && card["ask"]["revision"] == op["sourceContext"]["reviewRevision"]
                    && card["ask"]["options"] == op["sourceContext"]["options"]
                    && !adapters::render(&card)["openInSource"].yes(),
                "superseded",
            )?;
        }
        Ok(())
    }
    fn send(&mut self, op: &V, link: Option<&str>) -> Result<V> {
        let id = op["id"].s();
        if let Some(conn) = link {
            require(conn == "bridge", "refused")?;
            write_frame(
                &self.bridge,
                &obj!("operationId"=>id,"answer"=>&op["payload"]),
            )?;
        }
        let calls = self.source.get("calls")?.n().max(0) + 1;
        self.source.put("calls", &calls.into())?;
        self.source.put(
            &format!("proof/{id}"),
            &proof(if link.is_some() { "rung" } else { "picked up" }, id),
        )?;
        if self.crash {
            std::process::exit(77);
        }
        self.lookup(id)
    }
    fn lookup(&self, id: &str) -> Result<V> {
        let p = self.source.get(&format!("proof/{id}"))?;
        require(p != V::Null, "unknown")?;
        Ok(p)
    }
}

struct Server {
    core: Core,
    route: FixtureRoute,
}
impl Server {
    fn handle(&mut self, role: &str, m: &V) -> Result<V> {
        let c = &mut self.core;
        let r = &mut self.route;
        let id = m["id"].s();
        match (role, m["op"].s()) {
            ("admin", "configure") => configure(c)?,
            ("admin", "revoke") => c.revoke(Peer::Admin, id)?,
            ("admin", "crash-next") => r.crash = true,
            ("admin", "calls") => return Ok(r.source.get("calls")?.n().max(0).into()),
            ("intake", "hold") => {
                c.ingest(SOURCE, &m["event"], Some(&m["ask"]), Some("bridge"), false)?
            }
            ("intake", "settle" | "status") => c.ingest(SOURCE, &m["event"], None, None, false)?,
            ("intake", "card") => {
                if c.db.get("reader/source-1")? == V::Null {
                    c.start_reader(SOURCE, 0)?;
                }
                r.source.put("current", &m["card"])?;
                c.refresh(SOURCE,&obj!("version"=>1,"complete"=>true,"cursor"=>&m["cursor"],"cards"=>vec![m["card"].clone()]))?;
            }
            ("intake", "pickup") => {
                require(
                    r.source.get(&format!("proof/{id}"))?["level"].s() == "rung",
                    "refused",
                )?;
                r.source
                    .put(&format!("proof/{id}"), &proof("picked up", id))?;
                return c.reconcile(id, r);
            }
            ("read", op) => {
                c.authorize(Peer::Reader("device-1"), "read", SOURCE, NOW)?;
                return match op {
                    "snapshot" => c.snapshot(NOW),
                    "brief" => c.brief(Peer::Reader("device-1"), SOURCE, NOW),
                    "union" => c.union(&["core-1"], NOW),
                    "locate" => c.locate(&m["key"], m["revision"].n(), NOW),
                    "detail" => c.detail(&m["key"], m["revision"].n(), NOW),
                    "receipt" => c.receipt(id),
                    "reconcile" => c.reconcile(id, r),
                    _ => Err(Error("refused")),
                };
            }
            ("replica", "pull") => {
                return c.export(Peer::Replica("peer"), &m["transport"], SOURCE, NOW);
            }
            ("replica", "apply") => {
                c.authorize(Peer::Replica("peer"), "read", SOURCE, NOW)?;
                require(
                    m["batch"]["events"]
                        .list()
                        .iter()
                        .all(|e| e["source"].s() == SOURCE),
                    "refused",
                )?;
                c.apply_copy("core-1", &m["batch"], m["full"].yes())?;
            }
            ("decision" | "other-screen", op @ ("decide" | "reply")) => {
                let peer = Peer::Screen(if role == "decision" {
                    "device-1"
                } else {
                    "device-2"
                });
                let t = &m["transport"];
                c.transport(peer, t, op, SOURCE, NOW)?;
                let raw = t["payload"]["body"].s();
                return if op == "decide" {
                    c.decide(peer, raw, NOW, r, "")
                } else {
                    c.send_draft(peer, raw, NOW, r)
                };
            }
            _ => return Err(Error("refused")),
        }
        Ok(true.into())
    }
}
pub fn serve(dir: &Path, owner: &str) -> Result<()> {
    let mut core = Core::open(dir, owner)?;
    let source = Store::open(&dir.join("fixture"))?;
    let prior = core.db.get("reader/source-1")?;
    if prior != V::Null {
        let card = source.get("current")?;
        if card != V::Null {
            core.refresh(
                SOURCE,
                &obj!("version"=>1,"complete"=>true,"cursor"=>&prior["cursor"],"cards"=>vec![card]),
            )?;
        }
    }
    let (tx, rx) = mpsc::channel();
    let mut links = BTreeMap::new();
    for role in CHANNELS {
        let link = UnixStream::connect(dir.join("peers"))?;
        let reader = link.try_clone()?;
        links.insert(role, link);
        let tx = tx.clone();
        thread::spawn(move || {
            while let Ok(v) = read_frame(&reader) {
                if tx.send((role, Some(v))).is_err() {
                    return;
                }
            }
            let _ = tx.send((role, None));
        });
    }
    drop(tx);
    let mut server = Server {
        core,
        route: FixtureRoute {
            bridge: links["intake"].try_clone()?,
            source,
            crash: false,
        },
    };
    for (role, msg) in rx {
        let Some(msg) = msg else {
            if role == "intake" {
                server.core.disconnect("bridge");
            }
            if role == "admin" {
                break;
            }
            continue;
        };
        let answer = match server.handle(role, &msg) {
            Ok(v) => obj!("ok"=>v),
            Err(e) => obj!("error"=>e.0),
        };
        write_frame(&links[role], &answer)?;
    }
    Ok(())
}

pub mod axi;
pub mod broker;
pub mod demo;
pub mod hermes;
pub mod screens;
