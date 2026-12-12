mod common;
use anteroom_core::{V, delivery::Route, obj, parse};
use anteroom_tracer::{Scratch, axi::Axi};
use common::Server;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::PathBuf,
};
fn fixture() -> (Scratch, PathBuf) {
    let d = Scratch::new().unwrap();
    let exe = d.0.join("axi");
    fs::write(&exe, include_bytes!("fixtures/axi.cjs")).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    (d, exe)
}
fn card() -> V {
    obj!("id"=>"ticket","kind"=>"decision","version"=>"edition/one","title"=>"Pick a shade","body"=>"Review the sample",
 "actions"=>vec![obj!("id"=>"save","label"=>"Save","recommended"=>true)],
 "questions"=>vec![obj!("kind"=>"checkbox","name"=>"tags","options"=>"lime|mint"),obj!("kind"=>"text","name"=>"note")])
}
fn server(v: V) -> Server {
    configured(v, &[])
}
fn configured(v: V, extra: &[&str]) -> Server {
    let (d, exe) = fixture();
    fs::write(
        d.0.join("list"),
        r#"{"cards":[{"id":"ticket"}],"count":"1 of 1"}"#,
    )
    .unwrap();
    fs::write(d.0.join("ticket.json"), v.to_string()).unwrap();
    let mut flags = vec!["--axi", exe.to_str().unwrap()];
    flags.extend_from_slice(extra);
    Server::start(d, &flags)
}
fn change(s: &Server, cursor: &str, expected: &str) {
    fs::write(s.0.0.join("cursor"), cursor).unwrap();
    for _ in 0..150 {
        let v = s.rpc("read.sock", obj!("op"=>"watch"));
        if v["ok"]["freshness"].s() == expected
            && (expected == "stale" || v["ok"]["reloads"].n() >= cursor.parse().unwrap())
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    panic!("no stream update")
}
fn row(s: &Server) -> String {
    s.cli(&["list"], true)["items"].list()[0]["askId"]
        .s()
        .into()
}
fn acts(s: &Server) -> Vec<V> {
    fs::read_to_string(s.0.0.join("calls"))
        .unwrap()
        .lines()
        .map(|l| parse(l).unwrap())
        .filter(|v| v.list()[1].s() == "act")
        .collect()
}
#[test]
fn checked_card() {
    let s = server(card());
    let id = row(&s);
    let detail = s.cli(&["show", &id], true);
    assert_eq!(detail["render"]["recommended"].s(), "save");
    assert_eq!(detail["render"]["questions"].list().len(), 2);
    let args = [
        "answer",
        &id,
        "--action",
        "save",
        "--pick",
        "tags=mint",
        "--pick",
        "tags=lime",
        "--text",
        "note=a b; $(ignored)",
    ];
    let result = s.cli(&args, true);
    assert_eq!(result["level"].s(), "rung");
    let op = result["operationId"].s();
    let a = Axi::new(&s.0.0, s.0.0.join("axi")).unwrap();
    assert_eq!(a.lookup(op).unwrap()["level"].s(), "rung");
    s.cli(&args, false);
    let effects = acts(&s);
    assert_eq!(effects.len(), 1);
    assert_eq!(effects[0],parse(r#"["card","act","ticket","save","--version","edition/one","--answer","note=a b; $(ignored)","--answer","tags=mint","--answer","tags=lime"]"#).unwrap());
}
#[test]
fn versions_and_failures() {
    let s = server(card().without("version"));
    let id = row(&s);
    assert!(s.cli(&["show", &id], true)["render"]["openInSource"].yes());
    s.cli(&["decide", &id, "save"], false);
    let path = s.0.0.join("ticket.json");
    fs::write(&path, card().with("questions", vec![]).to_string()).unwrap();
    change(&s, "1", "fresh");
    let next = row(&s);
    assert_ne!(next, id);
    s.cli(&["decide", &id, "save"], false);
    fs::write(&path, "{}").unwrap();
    change(&s, "2", "stale");
    let stale = s.cli(&["list"], true);
    let item = &stale["items"].list()[0];
    assert_eq!(item["freshness"].s(), "stale");
    assert_eq!(item["askId"].s(), next);
    fs::write(&path, card().with("questions", vec![]).to_string()).unwrap();
    change(&s, "2", "fresh");
    fs::write(s.0.0.join("fail"), "").unwrap();
    let lost = s.cli(&["decide", &next, "save"], false);
    assert_eq!(lost["error"].s(), "unknown");
    assert_eq!(
        s.rpc(
            "read.sock",
            obj!("op"=>"receipt","id"=>&lost["operationId"])
        )["error"]
            .s(),
        "unknown"
    );
    s.cli(&["decide", &next, "save"], false);
    assert_eq!(acts(&s).len(), 1);
}
#[test]
#[ignore = "requires an external directory of local captures"]
fn captured_outputs() {
    let dir = PathBuf::from(std::env::var_os("AXI_FIXTURES").expect("AXI_FIXTURES"));
    let (d, exe) = fixture();
    symlink(&dir, d.0.join("capture")).unwrap();
    let a = Axi::new(&d.0, exe).unwrap();
    assert_eq!(a.list().unwrap().len(), 15);
    let mut counts = [0; 3];
    for entry in fs::read_dir(&dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap();
        if !name.starts_with("card-show-") || !name.ends_with(".json") {
            continue;
        }
        let raw = parse(&fs::read_to_string(entry.path()).unwrap()).unwrap();
        let v = a.show(raw["id"].s()).unwrap();
        assert!(v == raw);
        let mapped = anteroom_tracer::axi::map_card(&v).unwrap();
        assert!(anteroom_core::adapters::render(&mapped)["openInSource"].yes());
        counts[0] += 1;
        counts[1] += usize::from(!raw.has("version"));
        counts[2] += usize::from(!mapped["questions"].list().is_empty());
    }
    assert_eq!(counts, [4, 3, 1]);
    assert_eq!(
        fs::read_to_string(d.0.join("calls"))
            .unwrap()
            .lines()
            .count(),
        5
    );
}

#[test]
fn reread_before_launch() {
    let s = server(card().with("questions", vec![]));
    let id = row(&s);
    let d = s.cli(&["show", &id], true);
    let a = &d["ask"];
    let request = obj!("version"=>1,"operationId"=>"checked-once","channel"=>"decision",
 "caller"=>obj!("kind"=>"screen","deviceId"=>"local-screen"),
 "target"=>obj!("key"=>&d["key"],"askId"=>&id[..],"revision"=>&a["revision"],"expiresAt"=>&a["expiresAt"]),
 "decision"=>obj!("scope"=>"one-shot","choice"=>"save"));
    fs::write(
        s.0.0.join("ticket.json"),
        card()
            .with("questions", vec![])
            .with("version", "edition/two")
            .to_string(),
    )
    .unwrap();
    let response = s.rpc(
        "decision.sock",
        obj!("op"=>"decide","body"=>request.to_string()),
    );
    assert_eq!(response["error"].s(), "superseded");
    assert!(acts(&s).is_empty());
    fs::write(s.0.0.join("list"), r#"{"cards":[],"count":"0 of 1"}"#).unwrap();
    change(&s, "1", "stale");
    let snap = s.cli(&["list"], true);
    assert_eq!(snap["items"].list()[0]["freshness"].s(), "stale");
}

#[path = "common/gateway.rs"]
mod fake;

/// The demo uses one directory, two adapters and a new CLI process at each step.
#[test]
fn two_adapters() {
    let (port, worker) = fake::listen("resolved", "once");
    let s = configured(card(), &["--hermes", &port.to_string()]);
    let snap = s.cli(&["list"], true);
    let items = snap["items"].list();
    assert_eq!(items.len(), 2);
    let by_source = |name: &str| {
        items
            .iter()
            .find(|item| item["key"]["source"].s() == name)
            .unwrap()["askId"]
            .s()
    };
    let card = by_source("infinitary");
    let approval = by_source("hermes");
    let detail = s.cli(&["show", card], true);
    assert_eq!(detail["render"]["recommended"].s(), "save");
    let sent = s.cli(
        &[
            "answer",
            card,
            "--action",
            "save",
            "--pick",
            "tags=lime",
            "--text",
            "note=Reviewed",
        ],
        true,
    );
    assert_eq!(sent["level"].s(), "rung");
    assert_eq!(acts(&s).len(), 1);
    let detail = s.cli(&["show", approval], true);
    assert_eq!(detail["ask"]["detail"].s(), "printf example");
    let answer = s.cli(&["decide", approval, "once"], true);
    assert_eq!(answer["level"].s(), "picked up");
    let after = s.cli(&["list"], true);
    assert_eq!(after["items"].list().len(), 1);
    assert_eq!(after["items"].list()[0]["askId"].s(), card);
    assert!(s.cli(&["show", card], true)["claimed"].yes());
    drop(s);
    assert_eq!(worker.join().unwrap(), 1);
    println!(
        "infinitary {}",
        obj!("calls"=>1,"level"=>&sent["level"],"command"=>"answer")
    );
    println!(
        "hermes {}",
        obj!("calls"=>1,"level"=>&answer["level"],"command"=>"decide")
    );
}
#[test]
fn notes_are_informational() {
    let s = server(card().with("kind", "note"));
    let snap = s.cli(&["list"], true);
    let row = &snap["items"].list()[0];
    assert_eq!(row["kind"].s(), "note");
    assert!(!row.has("askId"));
    let id = row["key"]["occurrence"].s();
    let d = s.cli(&["show", id], true);
    assert_eq!(d["note"]["detail"].s(), "Review the sample");
    assert!(!d.has("ask"));
    s.cli(&["decide", id, "save"], false);
    assert!(acts(&s).is_empty());
}
#[test]
fn watch_reloads_and_polls_without_advancing_on_failure() {
    let mut s = server(card());
    let exe = s.0.0.join("axi");
    s.restart(&["--axi", exe.to_str().unwrap()]);
    assert!(
        fs::read_to_string(s.0.0.join("calls"))
            .unwrap()
            .contains(r#"["watch","--after","initial","--for","0","--channel","inf:cards,inf:cards:thread","--json"]"#)
    );
    assert_eq!(s.cli(&["watch"], true)["mode"].s(), "watch");
    fs::write(
        s.0.0.join("tasks"),
        r#"{"tasks":[{"key":"T-1","lane":"working"}],"count":"1 of 1"}"#,
    )
    .unwrap();
    change(&s, "1", "fresh");
    let w = s.cli(&["watch"], true);
    assert_eq!(w["tasks"].n(), 1);
    fs::write(s.0.0.join("watch-fail"), "").unwrap();
    fs::write(
        s.0.0.join("list"),
        r#"{"cards":[],"count":"0 open cards; nothing waits on you"}"#,
    )
    .unwrap();
    for _ in 0..100 {
        if s.rpc("read.sock", obj!("op"=>"watch"))["ok"]["mode"].s() == "poll" {
            assert!(s.cli(&["list"], true)["items"].list().is_empty());
            assert_eq!(s.cli(&["sources"], true)["infinitary"].s(), "fresh");
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("no fallback")
}
#[test]
#[ignore = "requires external watch captures"]
fn captured_watch() {
    let (d, exe) = fixture();
    symlink(
        std::env::var_os("AXI_WATCH").unwrap(),
        d.0.join("watch-capture"),
    )
    .unwrap();
    let first = anteroom_tracer::axi::watch(&exe, "", true).unwrap();
    let second = anteroom_tracer::axi::watch(&exe, first["cursor"].s(), false).unwrap();
    assert!(first["cursor"] != second["cursor"]);
    assert_eq!((first["changes"].n(), second["changes"].n()), (1, 1));
}
fn live_mac(guard: &std::path::Path, port: u16) -> std::process::Command {
    let mut script = std::process::Command::new("sh");
    script
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../scripts/live-mac.sh"
        ))
        .arg("--axi")
        .arg(guard)
        .args(["--hermes", &port.to_string()])
        .env(
            "CARGO_TARGET_DIR",
            std::path::Path::new(env!("CARGO_BIN_EXE_anteroom-core"))
                .parent()
                .unwrap()
                .parent()
                .unwrap(),
        );
    script
}
#[test]
fn live_script_only_reads_and_redacts() {
    let (d, exe) = fixture();
    let (port, worker) = fake::listen("cookie", "once");
    let jar = d.0.join("test jar");
    let host = std::net::Ipv4Addr::LOCALHOST;
    fs::write(
        &jar,
        format!(
            "# Netscape HTTP Cookie File\n\
        #HttpOnly_{host}\tFALSE\t/\tFALSE\t0\tsession\tfixture-token\n\
        {host}\tFALSE\t/api/webapp\tFALSE\t4102444800\tscope\tdemo\n\
        {host}\tFALSE\t/api/web\tFALSE\t0\twrong\tpath\n\
        {host}\tFALSE\t/\tFALSE\t1\told\texpired\n\
        {host}\tFALSE\t/\tTRUE\t0\ttls\tonly\n\
        example.org\tFALSE\t/\tFALSE\t0\twrong\thost\n"
        ),
    )
    .unwrap();
    fs::set_permissions(&jar, fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(
        d.0.join("list"),
        r#"{"cards":[{"id":"ticket"}],"count":"1 of 1"}"#,
    )
    .unwrap();
    fs::write(
        d.0.join("ticket.json"),
        card().with("kind", "note").to_string(),
    )
    .unwrap();
    let output = live_mac(&exe, port)
        .arg("--hermes-cookie-file")
        .arg(&jar)
        .args(["--seconds", "1"])
        .output()
        .unwrap();
    assert!(!String::from_utf8_lossy(&output.stderr).contains("fixture-token"));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("fixture-token"));
    assert!(output.status.success());
    assert_eq!(worker.join().unwrap(), 0);
    let log = String::from_utf8(output.stdout).unwrap();
    assert!(
        log.contains(r#""notes":1"#)
            && log.contains(r#""asks":1"#)
            && log.contains(r#""mode":"watch""#)
    );
    assert!(!log.contains("shade") && !log.contains("printf") && !log.contains("initial"));
    let calls = fs::read_to_string(d.0.join("calls")).unwrap();
    assert!(calls.contains("--after"));
    for line in calls.lines() {
        let v = parse(line).unwrap();
        assert!(
            matches!(v.list()[0].s(), "watch" | "card" | "task" | "project")
                && !matches!(v.list()[1].s(), "act" | "steer")
        );
    }
}

// Provider reads so far: card list, card show, task list.
fn counts(s: &Server) -> [usize; 3] {
    let calls = fs::read_to_string(s.0.0.join("calls")).unwrap();
    ["card\",\"list", "card\",\"show", "task\",\"list"].map(|pair| calls.matches(pair).count())
}
// Returns once the owner has applied the batch and watches from its cursor.
fn wake(s: &Server, batch: V) {
    let dir = &s.0.0;
    let next = format!("\"--after\",\"{}\"", batch["cursor"].s());
    fs::write(dir.join("next"), batch.to_string()).unwrap();
    fs::rename(dir.join("next"), dir.join("wake")).unwrap();
    for _ in 0..150 {
        if fs::read_to_string(dir.join("calls"))
            .unwrap()
            .contains(&next)
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    panic!("watch cursor did not advance")
}
fn batch(cursor: &str, changes: Vec<V>) -> V {
    obj!("cursor"=>cursor,"changes"=>changes)
}
// A whole `inf:cards` push: id, offer and lifecycle per open card.
fn cards_push(rows: &[(&str, &str)]) -> V {
    let rows: Vec<V> = rows
        .iter()
        .map(|(id, life)| obj!("id"=>*id,"offerId"=>"edition","lifecycleId"=>*life,"title"=>"Pick a shade"))
        .collect();
    obj!("channel"=>"inf:cards","payload"=>rows)
}

#[test]
fn watch_counts_noise_without_rereading_cards() {
    let s = server(card());
    let original = row(&s);
    let dir = &s.0.0;
    let resources = obj!("channel"=>"inf:computers:resources");
    let crews = obj!("channel"=>"inf:event","summary"=>r#"{"type":"crew_counts","working":1}"#);
    let noise = [resources.clone(), crews].into_iter().cycle().take(92);
    wake(&s, batch("noise", noise.collect()));
    assert_eq!(counts(&s), [1, 1, 1]);
    assert!(
        fs::read_to_string(dir.join("calls"))
            .unwrap()
            .contains(r#""--channel","inf:cards,inf:cards:thread","--json"]"#)
    );
    let moved = card()
        .with("body", "Changed")
        .with("version", "edition/two");
    fs::write(dir.join("ticket.json"), moved.to_string()).unwrap();
    wake(
        &s,
        batch("mixed", vec![resources, cards_push(&[("ticket", "two")])]),
    );
    assert_ne!(row(&s), original);
    assert_eq!(counts(&s), [1, 2, 2]);
    // A push without its whole payload cannot say which card moved.
    wake(
        &s,
        batch(
            "unclear",
            vec![obj!("channel"=>"inf:cards","summary"=>"[{\"id\"")],
        ),
    );
    assert_eq!(counts(&s), [2, 3, 3]);
}

fn list_cards(dir: &std::path::Path, ids: &[&str]) {
    let n = ids.len();
    let cards: Vec<V> = ids.iter().map(|id| obj!("id"=>*id)).collect();
    let list = obj!("cards"=>cards,"count"=>format!("{n} of {n}"));
    fs::write(dir.join("list"), list.to_string()).unwrap();
}
fn write_card(dir: &std::path::Path, id: &str, version: &str, thread: &str) {
    let raw = card()
        .with("id", id)
        .with("version", version)
        .with("thread", thread);
    fs::write(dir.join(format!("{id}.json")), raw.to_string()).unwrap();
}

#[test]
fn shows_only_changed_cards() {
    let (d, exe) = fixture();
    for id in ["one", "two", "three", "four"] {
        write_card(&d.0, id, "edition/one", "0 replies");
    }
    list_cards(&d.0, &["one", "two", "three"]);
    let s = Server::start(d, &["--axi", exe.to_str().unwrap()]);
    let dir = s.0.0.clone();
    let asks = || {
        let items = s.cli(&["list"], true)["items"].clone();
        let ids = items.list().iter().map(|i| i["askId"].s().to_owned());
        ids.collect::<Vec<_>>()
    };
    let before = asks();
    assert_eq!(before.len(), 3);
    let mut steps = vec![("startup", counts(&s))];
    // A crew at work. The door passes these pushes by without printing them.
    let burst: Vec<V> = (0..90)
        .map(|i| match i % 3 {
            0 => obj!("channel"=>"inf:tasks:delta","summary"=>r#"{"seq":4,"changed":[{"key":"T-1"… (900 more characters)"#),
            1 => obj!("channel"=>"inf:tasks","summary"=>r#"{"seq":5,"rows":[{"key":"T-1"… (4000 more characters)"#),
            _ => obj!("channel"=>"inf:event","summary"=>r#"{"type":"task_event","key":"T-1"… (90 more characters)"#),
        })
        .collect();
    wake(&s, batch("burst", burst));
    steps.push(("90 task and activity events", counts(&s)));
    // A reply on one card.
    write_card(&dir, "two", "edition/one", "1 replies");
    let messages = vec![obj!("who"=>"captain","text"=>"Looks right","at"=>1767225600000_i64)];
    let reply =
        obj!("channel"=>"inf:cards:thread","payload"=>obj!("cardId"=>"two","messages"=>messages));
    wake(&s, batch("reply", vec![reply]));
    steps.push(("one card thread", counts(&s)));
    let after_reply = asks();
    // A whole list adds a fourth card. Only that card is new.
    list_cards(&dir, &["one", "two", "three", "four"]);
    let four = [
        ("one", "one"),
        ("two", "one"),
        ("three", "one"),
        ("four", "one"),
    ];
    wake(&s, batch("added", vec![cards_push(&four)]));
    steps.push(("card list push adding a card", counts(&s)));
    assert_eq!(asks().len(), 4);
    // Two cards close and one card's offer moves.
    list_cards(&dir, &["one", "three"]);
    write_card(&dir, "three", "edition/two", "0 replies");
    let moved = cards_push(&[("one", "one"), ("three", "two")]);
    wake(&s, batch("moved", vec![moved]));
    steps.push(("card list push moving a version", counts(&s)));
    assert_eq!(asks().len(), 2);
    // A gap in the stream reloads everything.
    wake(&s, batch("gap", vec![]).with("reloaded", true));
    // A heartbeat at the recovered cursor must not report that same gap again.
    let heartbeat = anteroom_tracer::axi::watch(&dir.join("axi"), "gap", false).unwrap();
    assert!(!heartbeat["reloaded"].yes());
    steps.push(("gap", counts(&s)));
    eprintln!("provider reads [card list, card show, task list]: {steps:?}");
    assert_eq!(
        steps.iter().map(|(_, c)| *c).collect::<Vec<_>>(),
        [
            [1, 3, 1],
            [1, 3, 1],
            [1, 4, 2],
            [1, 5, 3],
            [1, 6, 4],
            [2, 8, 5]
        ]
    );
    assert_eq!(
        after_reply.iter().filter(|a| !before.contains(a)).count(),
        1
    );
    assert_eq!(s.cli(&["watch"], true)["shows"].n(), 8);
}

#[test]
fn live_hermes_lists_then_sends_once_with_pickup() {
    let (dir, guard) = fixture();
    let denied = std::process::Command::new(env!("CARGO_BIN_EXE_anteroom-core"))
        .args(["screens", "--dir"])
        .arg(&dir.0)
        .args(["--hermes", "1", "--send-hermes", "work"])
        .output()
        .unwrap();
    assert!(
        !denied.status.success()
            && String::from_utf8_lossy(&denied.stderr).contains("expected --allow-sends")
    );
    let send = ["--allow-sends", "--send-hermes", "work"];
    assert!(
        !live_mac(&guard, 1)
            .args(&send[1..])
            .output()
            .unwrap()
            .status
            .success()
    );
    let (port, worker) = fake::listen("live", "list");
    let out = live_mac(&guard, port)
        .arg("--hermes-sessions")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(worker.join().unwrap(), 0);
    assert_eq!(
        parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap(),
        V::Array(vec![obj!("id"=>"work","title"=>"Demo session")])
    );
    for (state, choice, session, calls) in [
        ("live", "absent", "other", 0),
        ("held", "held", "work", 0),
        ("live", "mismatch", "work", 1),
        ("live", "pickup", "work", 1),
    ] {
        let (port, worker) = fake::listen(state, choice);
        let mut script = live_mac(&guard, port);
        if choice == "pickup" {
            let jar = dir.0.join("jar");
            fs::write(
                &jar,
                concat!(
                    "#HttpOnly_localhost\tFALSE\t/\tFALSE\t0\tsession\tfixture-token\n",
                    "localhost\tFALSE\t/api\tFALSE\t0\tscope\tdemo\n",
                ),
            )
            .unwrap();
            fs::set_permissions(&jar, fs::Permissions::from_mode(0o600)).unwrap();
            script.arg("--hermes-cookie-file").arg(jar);
        }
        let out = script.args([send[0], send[1], session]).output().unwrap();
        assert!(!String::from_utf8_lossy(&out.stderr).contains("fixture-token"));
        assert!(!String::from_utf8_lossy(&out.stdout).contains("fixture-token"));
        assert_eq!(out.status.success(), choice == "pickup");
        assert_eq!(worker.join().unwrap(), calls);
        let output = std::str::from_utf8(&out.stdout).unwrap();
        if choice == "pickup" {
            let row = parse(output).unwrap();
            assert_eq!(row["sessionId"].s(), "work");
            assert_eq!(row["admissionId"].s(), "a");
            assert!(!row["messageId"].s().is_empty());
            anteroom_core::check("delivery-level", &row["receipt"]).unwrap();
            assert_eq!(row["receipt"]["level"].s(), "picked up");
        } else {
            assert!(!output.contains("picked up"));
        }
    }
    assert!(!dir.0.join("calls").exists());
}

#[test]
fn work_is_read_only_and_shows_only_changed_tasks() {
    let d = Scratch::new().unwrap();
    let exe = d.0.join("axi");
    fs::write(&exe, include_bytes!("fixtures/work-axi.cjs")).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    let file = d.0.join("work.json");
    let mut data: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/work.json")).unwrap();
    // More than one folder can describe the same project.
    let mut copy = data["projects"][0].clone();
    copy["folder"] = "second-folder".into();
    data["projects"].as_array_mut().unwrap().push(copy);
    for n in 10..19 {
        let mut done = data["tasks"][3].clone();
        done["key"] = format!("CAMP-{n}").into();
        data["tasks"].as_array_mut().unwrap().push(done);
    }
    fs::write(&file, data.to_string()).unwrap();
    let s = Server::start(d, &["--axi", exe.to_str().unwrap(), "--read-only"]);
    let read = || {
        let response = s.rpc("read.sock", obj!("op"=>"work"));
        assert!(response.has("ok"), "{response}");
        anteroom_core::check("work", &response["ok"]).unwrap();
        response["ok"].clone()
    };
    let work = read();
    assert_eq!(
        s.rpc("decision.sock", obj!("op"=>"work"))["error"].s(),
        "refused"
    );
    assert_eq!(work["freshness"].s(), "fresh");
    assert_eq!(work["chiefCardId"].s(), "camp");
    assert_eq!(work["allowance"].list()[0]["left"].s(), "62%");
    assert_eq!(work["cards"].list()[1]["from"].s(), "RIDGE-14");
    assert!(
        work["cards"].list()[1]["thread"]
            .s()
            .contains("meeting point")
    );
    assert!(!work.to_string().contains("not-for-display"));
    let project = |w: &V, key: &str| {
        w["projects"]
            .list()
            .iter()
            .find(|p| p["key"].s() == key)
            .unwrap()
            .clone()
    };
    assert_eq!(work["projects"].list().len(), 2);
    let ridge = project(&work, "RIDGE");
    assert_eq!(ridge["name"].s(), "Ridge walk");
    assert_eq!(ridge["counts"]["waiting"].n(), 1);
    let task = &ridge["tasks"].list()[0];
    assert_eq!(task["lines"].list()[0]["kind"].s(), "report");
    assert_eq!(ridge["latestAt"], task["lines"].list()[0]["at"]);
    assert!(task["outcome"].s().contains("two miles"));
    let camp = project(&work, "CAMP");
    assert_eq!(camp["counts"]["queued"].n(), 1);
    assert_eq!(camp["counts"]["done"].n(), 10);
    assert_eq!(camp["tasks"].list().len(), 9);
    let log = || fs::read_to_string(s.0.0.join("calls")).unwrap();
    let reads = || {
        let calls = log();
        [
            "project\",\"list",
            "task\",\"list",
            "task\",\"show",
            "task\",\"crewmate",
        ]
        .map(|pair| calls.matches(pair).count())
    };
    let push = |data: &mut serde_json::Value, cursor: &str| {
        data["cursor"] = cursor.into();
        data["changes"] =
            serde_json::json!([{"channel":"inf:cards:thread","payload":{"cardId":"map"}}]);
        let tmp = file.with_extension("tmp");
        fs::write(&tmp, data.to_string()).unwrap();
        fs::rename(tmp, &file).unwrap();
        for _ in 0..150 {
            if log().contains(&format!("\"--after\",\"{cursor}\"")) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
        panic!("no refresh")
    };
    assert_eq!(read(), work);
    assert_eq!(reads(), [1, 1, 11, 11]);
    push(&mut data, "same");
    assert_eq!(reads(), [2, 2, 11, 11]);
    data["tasks"][0]["activity"] = "idle".into();
    data["tasks"][0]["goal"] = "Changed goal".into();
    data["cards"][1]["thread"] = "New reply".into();
    push(&mut data, "changed");
    assert_eq!(reads(), [3, 3, 12, 12]);
    let changed = read();
    assert_eq!(
        project(&changed, "RIDGE")["tasks"].list()[0]["goal"].s(),
        "Changed goal"
    );
    assert_eq!(changed["cards"].list()[1]["thread"].s(), "New reply");
    // Losing one crew read must not discard a new goal or repeatedly show
    // unchanged tasks on every card push.
    data["tasks"][0]["title"] = "Updated route".into();
    data["tasks"][0]["goal"] = "Review the detour".into();
    data["tasks"][0]["lines"] = serde_json::Value::Null;
    push(&mut data, "missing");
    let partial = read();
    let project_row = project(&partial, "RIDGE");
    let task = &project_row["tasks"].list()[0];
    assert_eq!(task["freshness"].s(), "stale");
    assert_eq!(task["goal"].s(), "Review the detour");
    assert_eq!(task["lines"].list().len(), 3);
    push(&mut data, "still-missing");
    assert_eq!(reads(), [5, 5, 13, 13]);
    data["projects"][1]["key"] = "RIDGE".into();
    push(&mut data, "broken");
    let stale = read();
    assert_eq!(stale["freshness"].s(), "stale");
    assert_eq!(stale["projects"], partial["projects"]);
    for line in log().lines() {
        let args = parse(line).unwrap();
        assert!(matches!(
            (args.list()[0].s(), args.list()[1].s()),
            ("watch", _)
                | ("task", "list" | "show" | "crewmate")
                | ("card", "show" | "list")
                | ("project", "list")
                | ("allowance", "--json")
        ));
    }
}
