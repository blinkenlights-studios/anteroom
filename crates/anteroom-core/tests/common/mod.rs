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
    c.enroll("source-1", &example("source")).unwrap();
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
