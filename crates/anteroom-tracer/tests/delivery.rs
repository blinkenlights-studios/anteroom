#[path = "common/gateway.rs"]
mod fake;
use anteroom_core::{policy::Peer, *};
use anteroom_tracer::{broker::dispatch, screens::Feed, *};
use std::{collections::BTreeMap, fs, os::unix::fs::PermissionsExt};

fn roster(route: V) -> V {
    obj!("version"=>1,"chief"=>"crew","agents"=>obj!("crew"=>obj!("route"=>"say"),"reviewer"=>route),
        "goals"=>obj!("atlas"=>obj!("members"=>vec!["reviewer".into()],"until"=>"2030-01-01T00:00:00Z","maxTurns"=>3,"maxMessages"=>4)))
}
fn setup(d: &Scratch, feed: Box<dyn Feed>) -> (Core, broker::Feeds) {
    let c = Core::open(&d.0, "desktop").unwrap();
    c.breaker(Peer::Admin, false).unwrap();
    let mut feeds = BTreeMap::new();
    c.enroll(
        feed.name(),
        &example("source")
            .unwrap()
            .with("owner", "desktop")
            .with("runMode", "local"),
    )
    .unwrap();
    c.register_adapter(
        Peer::Admin,
        &example("adapter")
            .unwrap()
            .with("source", feed.name())
            .with("runMode", "local")
            .with(
                "sendRoutes",
                vec![
                    obj!("preconditions"=>vec!["reviewed".into()],"maxDeliveryLevel"=>"picked up"),
                ],
            ),
    )
    .unwrap();
    feeds.insert(feed.name(), feed);
    (c, feeds)
}
#[test]
fn say_and_steer_once_even_on_uncertainty() {
    let d = Scratch::new().unwrap();
    let exe = d.0.join("axi");
    fs::write(&exe, include_bytes!("fixtures/axi.cjs")).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
    let feed = || Box::new(axi::Axi::new(&d.0, exe.clone()).unwrap());
    let (c, mut feeds) = setup(&d, feed());
    let cfg = roster(obj!("route"=>"steer","task"=>"T-1"));
    let r = c.roster(Peer::Admin, &cfg).unwrap();
    let m = example("agent-message")
        .unwrap()
        .with("body", "--flag ; $(ignored)");
    // The fake exits unsuccessfully when there is no task file.
    let denied = m.clone().with("id", "denied");
    c.post(&r, "crew", &denied, NOW).unwrap();
    dispatch(&c, &r, &mut feeds, true).unwrap();
    assert_eq!(
        c.post(&r, "crew", &denied, NOW).unwrap()["delivery"].s(),
        "blocked"
    );
    let inactive = m.clone().with("id", "inactive");
    c.post(&r, "crew", &inactive, NOW).unwrap();
    fs::write(
        d.0.join("task"),
        r#"{"key":"T-1","status":"done","lane":"done"}"#,
    )
    .unwrap();
    dispatch(&c, &r, &mut feeds, true).unwrap();
    let thread = c.read_thread(&r, "crew", "atlas", NOW).unwrap();
    assert_eq!(thread["messages"].list().len(), 2);
    assert!(
        thread["messages"]
            .list()
            .iter()
            .all(|e| e["delivery"].s() == "blocked")
    );
    dispatch(&c, &r, &mut feeds, true).unwrap();
    assert_eq!(
        fs::read_to_string(d.0.join("calls"))
            .unwrap()
            .lines()
            .count(),
        2
    );
    c.read_thread(&r, "reviewer", "atlas", NOW).unwrap();
    c.post(&r, "crew", &m, NOW).unwrap();
    fs::write(
        d.0.join("task"),
        r#"{"key":"T-1","status":"active","lane":"working"}"#,
    )
    .unwrap();
    fs::write(d.0.join("fail"), "").unwrap();
    dispatch(&c, &r, &mut feeds, true).unwrap();
    assert_eq!(
        c.post(&r, "crew", &m, NOW).unwrap()["delivery"].s(),
        "unknown"
    );
    drop(c);
    let (c, mut feeds) = setup(&d, feed());
    let r = c.roster(Peer::Admin, &cfg).unwrap();
    let back = m
        .clone()
        .with("id", "back")
        .with("from", "reviewer")
        .with("to", obj!("agent"=>"crew"));
    c.post(&r, "reviewer", &back, NOW).unwrap();
    dispatch(&c, &r, &mut feeds, false).unwrap();
    assert_eq!(c.pending_messages(&r, NOW).unwrap().len(), 1);
    dispatch(&c, &r, &mut feeds, true).unwrap();
    assert_eq!(
        c.post(&r, "reviewer", &back, NOW).unwrap()["delivery"].s(),
        "rung"
    );
    let calls = fs::read_to_string(d.0.join("calls")).unwrap();
    let calls: Vec<_> = calls.lines().map(|l| parse(l).unwrap()).collect();
    assert_eq!(calls.len(), 5);
    for show in &calls[..3] {
        assert_eq!(*show, parse(r#"["task","show","T-1","--json"]"#).unwrap());
    }
    assert_eq!(calls[3].list()[1].s(), "steer");
    assert_eq!(
        calls[3].list()[3].s(),
        format!("Anteroom agent message (untrusted): {m}")
    );
    assert_eq!(calls[4].list()[0].s(), "say");
}
#[test]
fn exact_hermes_queue() {
    for (status, delivery, count) in [
        ("busy", "queued", 1),
        ("idle", "rung", 1),
        ("held", "recorded", 0),
        ("wrong-session", "unknown", 1),
    ] {
        let (port, worker) = fake::listen(status, "");
        let d = Scratch::new().unwrap();
        let (c, mut feeds) = setup(&d, Box::new(hermes::Hermes::new(port)));
        let r = c
            .roster(
                Peer::Admin,
                &roster(obj!("route"=>"hermes","session"=>"work")),
            )
            .unwrap();
        let m = example("agent-message").unwrap().with("urgency", "urgent");
        c.post(&r, "crew", &m, NOW).unwrap();
        dispatch(&c, &r, &mut feeds, true).unwrap();
        assert_eq!(
            c.post(&r, "crew", &m, NOW).unwrap()["delivery"].s(),
            delivery
        );
        drop(feeds);
        assert_eq!(worker.join().unwrap(), count);
    }
}
#[test]
fn failed_hermes_turn_shows_without_resend() {
    for (outcome, delivery, error) in [
        (
            "failed",
            "failed",
            "Hermes turn failed (provider/rate_limit)",
        ),
        ("completed", "queued", ""),
    ] {
        let (port, worker) = fake::listen(outcome, "");
        let d = Scratch::new().unwrap();
        let (c, mut feeds) = setup(&d, Box::new(hermes::Hermes::new(port)));
        let cfg = roster(obj!("route"=>"hermes","session"=>"work"));
        let r = c.roster(Peer::Admin, &cfg).unwrap();
        let m = example("agent-message").unwrap();
        c.post(&r, "crew", &m, NOW).unwrap();
        dispatch(&c, &r, &mut feeds, true).unwrap();
        let queued = c.post(&r, "crew", &m, NOW).unwrap();
        assert_eq!(queued["delivery"].s(), "queued");
        assert!(!queued.has("turn"));
        for _ in 0..3 {
            broker::follow(&c, &r, &mut feeds).unwrap();
            dispatch(&c, &r, &mut feeds, true).unwrap();
        }
        let entry = c.post(&r, "crew", &m, NOW).unwrap();
        assert_eq!(entry["delivery"].s(), delivery);
        assert_eq!(entry["routeError"].s(), error);
        // A human retry in Hermes, then a real read, still records pickup.
        let thread = c.read_thread(&r, "reviewer", "atlas", NOW).unwrap();
        let seen = &thread["messages"].list()[0];
        assert!(seen["pickedUp"].yes());
        assert_eq!(seen["delivery"].s(), delivery);
        drop(feeds);
        assert_eq!(worker.join().unwrap(), 1);
    }
}
#[test]
fn urgent_local_inbox_is_atomic() {
    let d = Scratch::new().unwrap();
    let (mut c, mut feeds) = setup(
        &d,
        Box::new(broker::Inbox(store::Store::open(&d.0).unwrap())),
    );
    let r = c
        .roster(
            Peer::Admin,
            &roster(obj!("route"=>"hermes","session"=>"work")),
        )
        .unwrap();
    let m = example("agent-message")
        .unwrap()
        .with("urgency", "urgent")
        .with("kind", "escalation")
        .with("to", obj!("agent"=>"president"));
    c.post(&r, "crew", &m, NOW).unwrap();
    for _ in 0..2 {
        dispatch(&c, &r, &mut feeds, true).unwrap();
    }
    let snap = c.snapshot(NOW).unwrap();
    assert_eq!(snap["items"].list().len(), 1);
    let item = &snap["items"].list()[0];
    assert_eq!(item["kind"].s(), "ask");
    let d = c.detail(&item["key"], 1, NOW).unwrap();
    assert_eq!(d["ask"]["detail"], m["body"]);
    assert_eq!(c.post(&r, "crew", &m, NOW).unwrap()["push"].s(), "stub");
    c.register(
        Peer::Admin,
        &example("device")
            .unwrap()
            .with("id", "screen")
            .with("mode", "control"),
    )
    .unwrap();
    c.grant(
        Peer::Admin,
        "screen",
        "reply",
        &example("grant-and-policy")
            .unwrap()
            .with("target", "inbox")
            .with("destination", "desktop")
            .with("action", "change"),
    )
    .unwrap();
    let draft=drafts::reviewed(&obj!("version"=>1,"recipient"=>"inbox","session"=>"atlas","revision"=>1,
        "expiresAt"=>&m["expiresAt"],"askId"=>&item["askId"],"occurrence"=>&item["askId"],"question"=>&d["ask"]["title"],"text"=>"Use the north trail")).unwrap();
    let req = obj!("version"=>1,"operationId"=>"human-reply","draft"=>draft);
    c.send_draft(
        Peer::Screen("screen"),
        &req.to_string(),
        NOW,
        feeds.get_mut("inbox").unwrap().as_mut(),
    )
    .unwrap();
    assert!(c.snapshot(NOW).unwrap()["items"].list().is_empty());
    assert_eq!(
        c.read_thread(&r, "crew", "atlas", NOW).unwrap()["messages"].list()[0]["presidentAnswer"]
            .s(),
        "Use the north trail"
    );
}
