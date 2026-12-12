mod common;
use common::Server;
#[path = "common/mcp.rs"]
mod mcp;
use anteroom_core::{obj, parse};
use anteroom_tracer::{Scratch, broker::Client};
use mcp::*;
use serde_json::json;
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    thread,
    time::{Duration, Instant},
};

#[test]
fn first_binding_is_ready_and_old_bindings_retire() {
    let d = Scratch::new().unwrap();
    let exe = d.0.join("axi");
    fs::write(&exe, include_bytes!("fixtures/axi.cjs")).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(d.0.join("list"), r#"{"count":0,"cards":[]}"#).unwrap();
    let args = parse(&send("first").to_string()).unwrap();
    let crew = d.0.join("bindings/crew");
    let mut s = Server::launch(d, &["--axi", exe.to_str().unwrap(), "--agents", ROSTER]);
    let start = Instant::now();
    while !crew.exists() {
        assert!(start.elapsed() < Duration::from_secs(10));
        thread::sleep(Duration::from_millis(1));
    }
    let first = Client::open(&s.0.0, &crew)
        .unwrap()
        .call("send_message", &args)
        .unwrap();
    assert_eq!(first["message"]["id"].s(), "first");
    for socket in ["read.sock", "decision.sock"] {
        assert!(s.rpc(socket, obj!("op"=>"ready"))["ok"]["pid"].n() > 0);
    }

    let old = fs::read_to_string(&crew).unwrap();
    let mut cfg: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/agents.json")).unwrap();
    cfg["agents"].as_object_mut().unwrap().remove("reviewer");
    cfg["goals"]["atlas"]["members"] = json!(["crew"]);
    let path = s.0.0.join("reduced.json");
    fs::write(&path, cfg.to_string()).unwrap();
    s.restart(&[
        "--axi",
        exe.to_str().unwrap(),
        "--agents",
        path.to_str().unwrap(),
    ]);
    assert!(!s.0.0.join("bindings/reviewer").exists());
    assert!(fs::read_to_string(crew).unwrap() != old);
    let stale = obj!("binding"=>old,"tool"=>"read_thread","arguments"=>obj!("goalId"=>"atlas"));
    assert_eq!(s.rpc("agent.sock", stale)["error"].s(), "refused");
}

#[test]
fn bound_tools_and_cli() {
    let mut s = Server::start(Scratch::new().unwrap(), &["--agents", ROSTER]);
    let mut crew = Mcp::open(&s, "crew");
    let mut reviewer = Mcp::open(&s, "reviewer");
    for who in ["president", "reviewer", "crew"] {
        let mut forged = send("a");
        forged["from"] = json!(who);
        assert_eq!(crew.call("send_message", forged)["error"], "refused");
    }
    let result = crew.call("send_message", send("a"));
    assert_eq!(result["message"]["from"], "crew");
    assert_eq!(result["delivery"], "recorded");
    assert_eq!(result, crew.call("send_message", send("a")));
    let thread = json!({"goalId":"atlas"});
    assert_eq!(
        reviewer.call("read_thread", thread.clone())["messages"][0]["pickedUp"],
        true
    );
    assert_eq!(
        reviewer.call("report_done", words("done"))["message"]["to"]["goal"],
        "atlas"
    );
    assert_eq!(
        crew.call("ask_president", words("ask"))["delivery"],
        "inbox"
    );
    assert_eq!(s.cli(&["list"], true)["items"].list().len(), 1);
    s.cli(&["answer", "urgent-ask", "--text", "Proceed"], true);
    let path = s.0.0.join("bindings/mate");
    let out = s.cli(
        &[
            "agent",
            "--binding",
            path.to_str().unwrap(),
            "read_thread",
            &thread.to_string(),
        ],
        true,
    );
    assert_eq!(out["messages"].list()[2]["presidentAnswer"].s(), "Proceed");
    assert_eq!(
        s.rpc("agent.sock", obj!("op"=>"snapshot","binding"=>"crew"))["error"].s(),
        "refused"
    );
    assert_eq!(
        s.rpc("read.sock", obj!("op"=>"read_thread"))["error"].s(),
        "refused"
    );
    let file = s.0.0.join("bindings/crew");
    let saved = s.0.0.join("saved");
    fs::rename(&file, &saved).unwrap();
    assert!(crew.call("read_thread", thread.clone())["error"].is_string());
    fs::rename(&saved, &file).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(crew.call("read_thread", thread.clone())["error"], "refused");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    s.restart(&["--agents", ROSTER]);
    assert_eq!(
        crew.call("read_thread", thread)["messages"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}
