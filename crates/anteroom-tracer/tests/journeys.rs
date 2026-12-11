use anteroom_tracer::demo;
use std::path::Path;
const EXE: &str = env!("CARGO_BIN_EXE_anteroom-core");
#[test]
fn offline_reconnect() {
    demo::offline(Path::new(EXE)).unwrap();
}
#[test]
fn crash_and_recover() {
    demo::recover(Path::new(EXE)).unwrap();
}
#[test]
fn brief_replays() {
    demo::brief(Path::new(EXE)).unwrap();
}
