mod common;
#[path = "common/gateway.rs"]
mod fake;
#[path = "common/mcp.rs"]
mod mcp;
use anteroom_core::obj;
use anteroom_tracer::Scratch;
use common::Server;
use mcp::*;
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn through_anteroom() {
    let d = Scratch::new().unwrap();
    let exe = d.0.join("axi");
    fs::write(&exe, include_bytes!("fixtures/axi.cjs")).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(
        d.0.join("list"),
        r#"{"count":"0 open cards; nothing waits on you","cards":[]}"#,
    )
    .unwrap();
    fs::write(
        d.0.join("task"),
        r#"{"key":"T-1","status":"active","lane":"working"}"#,
    )
    .unwrap();
    fs::write(
        d.0.join("tasks"),
        r#"{"count":"1 of 1","tasks":[{"key":"T-1","lane":"working"}]}"#,
    )
    .unwrap();
    let (port, gateway) = fake::listen("busy", "restart");
    let port = port.to_string();
    let args = [
        "--axi",
        exe.to_str().unwrap(),
        "--hermes",
        &port,
        "--agents",
        ROSTER,
        "--allow-sends",
    ];
    let mut s = Server::start(d, &args);
    let roster = s.rpc("read.sock", obj!("op"=>"roster"));
    assert_eq!(roster["ok"]["chief"].s(), "mate");
    assert_eq!(
        roster["ok"]["agents"].list(),
        &[
            obj!("id"=>"crew","source"=>"infinitary"),
            obj!("id"=>"mate","source"=>"infinitary"),
            obj!("id"=>"reviewer","source"=>"hermes"),
        ]
    );
    assert_eq!(roster["ok"]["goals"].list()[0]["goalId"].s(), "atlas");
    let thread = obj!("op"=>"thread","goalId"=>"atlas");
    let mut crew = Mcp::open(&s, "crew");
    let mut hermes = Mcp::open(&s, "reviewer");
    let goal = json!({"goalId":"atlas"});
    let req = crew.call("send_message", send("trail"));
    assert_eq!(req["delivery"], "queued");
    assert_eq!(req, crew.call("send_message", send("trail")));
    assert_eq!(req["pickedUp"], false);
    let mut pending = req.clone();
    pending["answered"] = json!(false);
    pending["answerId"] = Value::Null;
    pending["answerBody"] = Value::Null;
    let screen = s.rpc("read.sock", thread.clone());
    assert_eq!(screen["ok"]["members"].list().len(), 2);
    assert_eq!(screen["ok"]["messages"].list().len(), 1);
    assert_eq!(
        screen["ok"]["messages"].list()[0].to_string(),
        pending.to_string()
    );
    println!("1. Crew requested a finding through MCP. Hermes queued trail.");

    s.restart(&args);
    assert_eq!(s.cli(&["sources"], true)["hermes"].s(), "fresh");
    assert_eq!(
        crew.call("read_thread", goal.clone())["messages"],
        json!([pending])
    );
    assert_eq!(req, crew.call("send_message", send("trail")));
    let t = hermes.call("read_thread", goal.clone());
    assert_eq!(t["messages"].as_array().unwrap().len(), 1);
    let first = &t["messages"][0];
    assert_eq!(first["pickedUp"], true);
    assert_eq!(first["message"], req["message"]);
    let mut response = send("finding");
    response["replyTo"] = first["message"]["id"].clone();
    response["to"] = json!({"agent":first["message"]["from"]});
    response["kind"] = json!("finding");
    response["body"] = json!("The north trail is shorter.");
    let reply = hermes.call("send_message", response.clone());
    assert_eq!(reply["delivery"], "rung");
    assert_eq!(reply, hermes.call("send_message", response));
    println!(
        "2. After an owner restart, the same MCP clients resumed and linked finding to trail."
    );

    let calls = fs::read_to_string(s.0.0.join("calls")).unwrap();
    let steers: Vec<Value> = calls
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .filter(|v: &Value| v[1] == "steer")
        .collect();
    assert_eq!(steers.len(), 1);
    assert_eq!(steers[0][2], "T-1");
    let delivered: Value = serde_json::from_str(
        steers[0][3]
            .as_str()
            .unwrap()
            .strip_prefix("Anteroom agent message (untrusted): ")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(delivered, reply["message"]);
    let t = crew.call("read_thread", goal.clone());
    assert_eq!(t["messages"][0]["answer"], "finding");
    // A queue receipt remains true even when the screen can show a later reply.
    let screen = s.rpc("read.sock", thread.clone());
    let request = &screen["ok"]["messages"].list()[0];
    assert_eq!(request["delivery"].s(), "queued");
    assert!(request["answered"].yes());
    assert_eq!(t["messages"][0]["answered"], true);
    assert_eq!(t["messages"][0]["answerId"], "finding");
    assert_eq!(t["messages"][0]["answerBody"], reply["message"]["body"]);
    assert_eq!(t["messages"][1]["pickedUp"], true);
    println!("3. One task steer delivered the linked answer to T-1.");

    let mut ask = words("choose");
    ask["body"] = json!("Use the north trail?");
    for _ in 0..2 {
        assert_eq!(crew.call("ask_president", ask.clone())["delivery"], "inbox");
    }
    let t = crew.call("read_thread", goal.clone());
    let question = &t["messages"][2];
    assert_eq!(question["answered"], false);
    assert_eq!(question.get("answerId"), Some(&Value::Null));
    assert_eq!(question.get("answerBody"), Some(&Value::Null));
    let list = s.cli(&["list"], true);
    assert_eq!(list["items"].list().len(), 1);
    assert_eq!(list["items"].list()[0]["askId"].s(), "urgent-choose");
    assert_eq!(
        s.cli(&["show", "urgent-choose"], true)["ask"]["detail"].s(),
        "Use the north trail?"
    );
    println!("4. One urgent escalation opened one President ask.");

    let mut forged = send("forged");
    forged["from"] = json!("president");
    assert_eq!(crew.call("send_message", forged)["error"], "refused");
    println!("5. The broker refused a forged President sender.");

    assert_eq!(
        hermes.call("report_done", words("summary"))["message"]["kind"],
        "finding"
    );
    let mut again = send("loop");
    again["replyTo"] = json!("finding");
    assert_eq!(crew.call("send_message", again)["error"], "turn cap");
    assert_eq!(
        crew.call("read_thread", goal.clone())["messages"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        s.rpc("read.sock", obj!("op"=>"sources"))["ok"]["hermes"].s(),
        "fresh"
    );
    // Reopen with the gateway offline. Neither the ask nor the calls may duplicate.
    s.restart(&args);
    assert_eq!(s.cli(&["list"], true)["items"].list().len(), 1);
    let receipt = s.cli(
        &["answer", "urgent-choose", "--text", "Take the north trail."],
        true,
    );
    let t = crew.call("read_thread", goal);
    assert_eq!(t["messages"][2]["message"]["id"], "choose");
    assert_eq!(t["messages"][2]["presidentAnswer"], "Take the north trail.");
    assert_eq!(t["messages"][2]["answered"], true);
    assert_eq!(t["messages"][2]["answerId"], receipt["operationId"].s());
    assert_eq!(
        t["messages"][2]["answerBody"],
        t["messages"][2]["presidentAnswer"]
    );
    let screen = s.rpc("read.sock", thread);
    assert_eq!(screen["ok"].to_string(), t.to_string());
    assert_eq!(crew.call("report_done", words("turn"))["error"], "turn cap");
    for id in ["five", "six"] {
        assert_eq!(hermes.call("report_done", words(id))["message"]["id"], id);
    }
    assert_eq!(
        hermes.call("report_done", words("seven"))["error"],
        "message cap"
    );
    assert_eq!(
        fs::read_to_string(s.0.0.join("calls"))
            .unwrap()
            .matches("\"steer\"")
            .count(),
        1
    );
    drop(s);
    assert_eq!(gateway.join().unwrap(), 1);
    println!(
        "6. The asker read the reviewed answer. Both caps held. One Hermes prompt and one steer total."
    );
}

#[test]
fn read_only_restart_preserves_threads_without_agent_access() {
    let mut s = Server::start(Scratch::new().unwrap(), &["--agents", ROSTER]);
    let mut crew = Mcp::open(&s, "crew");
    assert_eq!(
        crew.call("ask_president", words("check"))["delivery"],
        "inbox"
    );
    let thread = obj!("op"=>"thread","goalId"=>"atlas");
    let before = s.rpc("read.sock", thread.clone());
    s.restart(&["--agents", ROSTER, "--read-only"]);
    assert!(s.rpc("read.sock", obj!("op"=>"roster"))["ok"]["readOnly"].yes());
    assert!(std::os::unix::net::UnixStream::connect(s.0.0.join("agent.sock")).is_err());
    assert!(!s.0.0.join("bindings/crew").exists());
    assert_eq!(
        s.cli(&["answer", "urgent-check", "--text", "test"], false)["error"].s(),
        "refused"
    );
    assert_eq!(s.rpc("read.sock", thread), before);
    assert_eq!(
        s.rpc("read.sock", obj!("op"=>"work"))["error"].s(),
        "refused"
    );
}
