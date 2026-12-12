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
