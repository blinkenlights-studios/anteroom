mod common;
use anteroom_core::obj;
use anteroom_tracer::Scratch;
use common::Server;
#[test]
fn separate_channels() {
    let s = Server::start(Scratch::new().unwrap(), &["--fixture"]);
    let snap = s.cli(&["list"], true);
    assert_eq!(snap["items"].list().len(), 3);
    for cursor in [&snap["cursor"], &obj!("desktop"=>999)] {
        assert_eq!(
            s.rpc("read.sock", obj!("op"=>"refresh","cursor"=>cursor))["ok"],
            snap
        );
    }
    for (socket, op) in [
        ("decision.sock", "snapshot"),
        ("read.sock", "decide"),
        ("decision.sock", "configure"),
    ] {
        assert_eq!(s.rpc(socket, obj!("op"=>op))["error"].s(), "refused");
    }
    let detail = s.cli(&["show", "colour"], true);
    assert!(!detail["ask"].has("returnPath"));
    assert_eq!(detail["ask"]["options"].list().len(), 2);
    s.cli(&["decide", "colour", "purple"], false);
    let reply = s.cli(&["decide", "colour", "blue"], true);
    assert_eq!(reply["level"].s(), "picked up");
    assert_eq!(
        s.rpc(
            "read.sock",
            obj!("op"=>"receipt","id"=>&reply["operationId"])
        )["ok"]["level"],
        reply["level"]
    );
    assert_eq!(
        s.cli(&["decide", "colour", "green"], false)["error"].s(),
        "already answered"
    );
}
#[test]
fn reviewed_answers() {
    let s = Server::start(Scratch::new().unwrap(), &["--fixture"]);
    s.cli(&["answer", "message", "--text", "A line\nwith λ"], true);
    s.cli(&["answer", "colour", "--pick", "blue"], true);
    s.cli(&["decide", "survey", "blue"], false);
    for invalid in ["tags=orange", "other=blue"] {
        s.cli(
            &["answer", "survey", "--action", "blue", "--pick", invalid],
            false,
        );
    }
    s.cli(
        &[
            "answer",
            "survey",
            "--action",
            "blue",
            "--pick",
            "tags=blue",
            "--pick",
            "tags=blue",
        ],
        false,
    );
    s.cli(
        &[
            "answer",
            "survey",
            "--action",
            "blue",
            "--pick",
            "tags=blue",
            "--pick",
            "tags=green",
        ],
        true,
    );
}
#[test]
fn readiness_requires_live_owner() {
    let scratch = Scratch::new().unwrap();
    let path = scratch.0.clone();
    for role in ["read", "decision"] {
        drop(std::os::unix::net::UnixListener::bind(path.join(format!("{role}.sock"))).unwrap());
    }
    let mut s = Server::start(scratch, &["--fixture"]);
    let pid = s.cli(&["ready"], true)["pid"].n();
    assert!(pid > 0);
    s.cli(&["ready", "0"], false);
    s.cli(&["ready", &pid.to_string()], true);
    s.restart(&["--fixture"]);
    s.cli(&["ready", &pid.to_string()], false);
}

#[test]
fn codec_exits_quietly_on_closed_pipe() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut child = Command::new("node")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../anteroom-core/wire.cjs"
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    writeln!(child.stdin.take().unwrap(), r#"["parse",0,"1"]"#).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success() && output.stderr.is_empty());
}
#[test]
fn read_only_owner_refuses_screen_writes() {
    let s = Server::start(Scratch::new().unwrap(), &["--fixture", "--read-only"]);
    assert_eq!(s.cli(&["list"], true)["items"].list().len(), 3);
    assert_eq!(
        s.cli(&["decide", "colour", "blue"], false)["error"].s(),
        "refused"
    );
    assert_eq!(
        s.cli(&["answer", "message", "--text", "hello"], false)["error"].s(),
        "refused"
    );
    assert!(!s.cli(&["show", "colour"], true)["claimed"].yes());
}
