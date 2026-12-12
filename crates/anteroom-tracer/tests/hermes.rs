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
#[test]
fn observes_unsolicited_settlement() {
    let (s, worker) = gateway("stream", "once");
    for _ in 0..40 {
        let v = s.rpc("read.sock", obj!("op"=>"snapshot"));
        if v["ok"]["items"].list().is_empty() {
            assert_eq!(v["ok"]["cursor"]["desktop"].n(), 2);
            drop(s);
            assert_eq!(worker.join().unwrap(), 0);
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("no settlement");
}
#[test]
fn reconnect_resumes_saved_watermark() {
    let (mut s, worker) = gateway("resolved", "once");
    let (port, other) = fake::listen("replay", "once");
    s.restart(&["--hermes", &port.to_string()]);
    assert_eq!(s.cli(&["sources"], true)["hermes"].s(), "fresh");
    drop(s);
    assert_eq!(worker.join().unwrap() + other.join().unwrap(), 0);
}

#[test]
fn refuses_exposed_cookie_jar_before_serving() {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
        process::Command,
    };
    let d = Scratch::new().unwrap();
    let jar = d.0.join("jar");
    fs::write(&jar, "fixture-token").unwrap();
    let refused = |file: &std::path::Path| {
        let out = Command::new(env!("CARGO_BIN_EXE_anteroom-core"))
            .args(["screens", "--dir"])
            .arg(&d.0)
            .args(["--hermes-cookie-file"])
            .arg(file)
            .args(["--hermes", "1"])
            .output()
            .unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains("private cookie file") && !error.contains("fixture-token"));
    };
    for mode in [0o640, 0o604] {
        fs::set_permissions(&jar, fs::Permissions::from_mode(mode)).unwrap();
        refused(&jar);
    }
    fs::set_permissions(&jar, fs::Permissions::from_mode(0o600)).unwrap();
    let link = d.0.join("link");
    symlink(&jar, &link).unwrap();
    refused(&link);
    refused(&d.0);
}
