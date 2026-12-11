#![allow(dead_code)]
use anteroom_core::*;
use std::{fs, path::PathBuf};
pub struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "anteroom-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
pub fn fixture(name: &str) -> V {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(format!("{name}.json"));
    parse(&fs::read_to_string(path).unwrap()).unwrap()
}
pub fn example(name: &str) -> V {
    fixture(&format!("primitives/examples/{name}"))
}
pub fn flow(name: &str, i: usize) -> V {
    fixture(&format!("primitives/flows/{name}")).list()[i]["message"].clone()
}
pub const NOW: &str = "2029-01-01T00:00:00Z";
pub const LATE: &str = "2031-01-01T00:00:00Z";

pub fn core(d: &Scratch) -> Core {
    let c = Core::open(&d.0, "core-1").unwrap();
    let src = example("source");
    c.enroll(
        "source-1",
        &src.clone().with("runMode", "fixture").with(
            "endpoint",
            src["endpoint"].clone().with("targetId", "session-1"),
        ),
    )
    .unwrap();
    c.register_adapter(
        Peer::Admin,
        &example("adapter").with("runMode", "fixture").with(
            "sendRoutes",
            vec![obj!("preconditions"=>vec![V::from("reviewed")],"maxDeliveryLevel"=>"reply seen")],
        ),
    )
    .unwrap();
    c
}
pub fn hold(c: &mut Core) {
    c.ingest(
        "source-1",
        &example("event"),
        Some(&example("ask")),
        Some("link"),
        false,
    )
    .unwrap();
}
pub fn open_core() -> (Scratch, Core) {
    let dir = Scratch::new();
    let mut c = core(&dir);
    hold(&mut c);
    (dir, c)
}

use anteroom_core::{
    delivery::{Route, proof},
    policy::Peer,
};
pub fn permissions(c: &Core, id: &str, purposes: &[&str]) {
    c.register(
        Peer::Admin,
        &example("device")
            .with("id", id)
            .with("mode", "control")
            .with("expiresAt", "2035-01-01T00:00:00Z"),
    )
    .unwrap();
    c.breaker(Peer::Admin, false).unwrap();
    for p in purposes {
        c.grant(
            Peer::Admin,
            id,
            p,
            &example("grant-and-policy")
                .with("target", "source-1")
                .with("destination", "core-1")
                .with("action", if *p == "read" { "read" } else { "change" })
                .with("expiresAt", "2035-01-01T00:00:00Z"),
        )
        .unwrap();
    }
}
pub fn decision() -> V {
    example("decision-envelope")
}
pub const SCREEN: Peer = Peer::Screen("device-1");
pub struct Fake {
    pub calls: usize,
    pub level: &'static str,
    pub ceiling: &'static str,
    pub busy: bool,
    pub link: Option<String>,
}
impl Default for Fake {
    fn default() -> Self {
        Self {
            calls: 0,
            level: "picked up",
            ceiling: "picked up",
            busy: false,
            link: None,
        }
    }
}
impl Route for Fake {
    fn ceiling(&self) -> &str {
        self.ceiling
    }
    fn verify(&self, _: &V) -> Result<()> {
        require(!self.busy, "refused")
    }
    fn send(&mut self, op: &V, link: Option<&str>) -> Result<V> {
        self.calls += 1;
        self.link = link.map(str::to_string);
        self.lookup(op["id"].s())
    }
    fn lookup(&self, id: &str) -> Result<V> {
        require(!self.level.is_empty(), "unknown")?;
        Ok(proof(self.level, id))
    }
}
