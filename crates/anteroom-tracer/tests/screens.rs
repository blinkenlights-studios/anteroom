use anteroom_core::{V, obj, parse};
use anteroom_tracer::{Scratch, read_frame, write_frame};
use std::{
    os::unix::net::UnixStream,
    process::{Child, Command},
    thread,
    time::Duration,
};

struct Server(Scratch, Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.1.kill();
        let _ = self.1.wait();
    }
}
impl Server {
    fn start() -> Self {
        let d = Scratch::new().unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_anteroom-core"))
            .args(["screens", "--dir"])
            .arg(&d.0)
            .arg("--fixture")
            .spawn()
            .unwrap();
        let mut s = Self(d, child);
        for _ in 0..500 {
            if s.0.0.join("decision.sock").exists() {
                return s;
            }
            assert!(s.1.try_wait().unwrap().is_none());
            thread::sleep(Duration::from_millis(10));
        }
        panic!("no socket")
    }
    fn cli(&self, args: &[&str], pass: bool) -> V {
        let out = Command::new(env!("CARGO_BIN_EXE_anteroom"))
            .arg("--dir")
            .arg(&self.0.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), pass, "{out:?}");
        parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
    }
    fn rpc(&self, socket: &str, v: V) -> V {
        let link = UnixStream::connect(self.0.0.join(socket)).unwrap();
        write_frame(&link, &v).unwrap();
        read_frame(link).unwrap()
    }
}
#[test]
fn separate_channels() {
    let s = Server::start();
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
    let s = Server::start();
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
