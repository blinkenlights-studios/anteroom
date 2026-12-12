mod common;
use anteroom_core::obj;
use anteroom_tracer::Scratch;
use common::Server;
#[path = "common/gateway.rs"]
mod fake;
fn gateway(status: &'static str, choice: &'static str) -> (Server, std::thread::JoinHandle<usize>) {
    let (port, worker) = fake::listen(status, choice);
    (
        Server::start(Scratch::new().unwrap(), &["--hermes", &port.to_string()]),
        worker,
    )
}
#[test]
fn gateway_approval() {
    let (s, worker) = gateway("resolved", "once");
    let snap = s.cli(&["list"], true);
    let id = snap["items"].list()[0]["askId"].s();
    let d = s.cli(&["show", id], true);
    assert_eq!(d["ask"]["kind"].s(), "permission");
    assert_eq!(
        s.rpc("read.sock", obj!("op"=>"sources"))["ok"]["hermes"].s(),
        "fresh"
    );
    assert_eq!(d["ask"]["detail"].s(), "printf example");
    assert_eq!(d["ask"]["options"].list().len(), 2);
    s.cli(&["decide", id, "always"], false);
    let receipt = s.cli(&["decide", id, "once"], true);
    assert_eq!(receipt["level"].s(), "picked up");
    assert!(s.cli(&["list"], true)["items"].list().is_empty());
    drop(s);
    assert_eq!(worker.join().unwrap(), 1);
}
fn race(status: &'static str, reason: &str) {
    let (s, worker) = gateway(status, "deny");
    let snap = s.cli(&["list"], true);
    let id = snap["items"].list()[0]["askId"].s();
    let response = s.cli(&["decide", id, "deny"], false);
    assert_eq!(response["error"].s(), reason);
    let r = s.rpc(
        "read.sock",
        obj!("op"=>"receipt","id"=>&response["operationId"]),
    );
    if reason == "unknown" {
        assert_eq!(r["error"].s(), reason);
    } else {
        assert_eq!(r["ok"]["state"].s(), reason);
    }
    drop(s);
    assert_eq!(worker.join().unwrap(), 1);
}
#[test]
fn other_viewer() {
    race("already_resolved", "already answered")
}
#[test]
fn mismatch_response() {
    race("mismatch", "unknown")
}
#[test]
fn lost_response() {
    race("lost", "unknown")
}
#[test]
fn withdrawn_before_send() {
    let (s, worker) = gateway("withdrawn", "once");
    let snap = s.cli(&["list"], true);
    let id = snap["items"].list()[0]["askId"].s();
    assert_eq!(
        s.cli(&["decide", id, "once"], false)["error"].s(),
        "superseded"
    );
    drop(s);
    assert_eq!(worker.join().unwrap(), 0);
}
