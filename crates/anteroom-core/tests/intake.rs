mod common;
use anteroom_core::*;
use common::*;

#[test]
fn screen_restart_and_replay() {
    let (_d, mut c) = open_core();
    let first = c.snapshot(NOW).unwrap();
    hold(&mut c);
    assert_eq!(first, c.snapshot(NOW).unwrap());
    assert_eq!(first["cursor"]["core-1"].n(), 1);
    let k = key(&example("event"));
    let detail = c.detail(&k, 1, NOW).unwrap();
    assert_eq!(detail["owner"].s(), "core-1");
    assert!(!detail["ask"].has("returnPath"));
    assert_eq!(c.detail(&k, 2, NOW), Err(Error("superseded")));
    c.disconnect("other");
    assert!(c.detail(&k, 1, NOW).is_ok());
    c.disconnect("link");
    assert_eq!(c.detail(&k, 1, NOW), Err(Error("stale")));
}
#[test]
fn dead_core_has_no_live_wait() {
    let (d, c) = open_core();
    drop(c);
    let c = core(&d);
    let row = &c.snapshot(NOW).unwrap()["items"].list()[0].clone();
    assert_eq!(row["askId"].s(), "ask-1");
    assert_eq!(row["freshness"].s(), "stale");
    assert_eq!(c.db.winner("ask-1").unwrap(), V::Null);
}
#[test]
fn expiry_returns_prompt_once() {
    let (_d, mut c) = open_core();
    assert_eq!(c.expire(LATE).unwrap(), ["link"]);
    assert!(c.expire(LATE).unwrap().is_empty());
    assert_eq!(
        c.detail(&key(&example("event")), 1, LATE),
        Err(Error("expired"))
    );
}
#[test]
fn overloaded_status_and_unenrolled_input() {
    let d = Scratch::new();
    let mut c = core(&d);
    let status = example("event")
        .with("kind", "status")
        .with("payload", obj!("state"=>"idle"));
    assert!(c.ingest("foreign", &status, None, None, false).is_err());
    assert!(
        c.ingest("source-1", &status, None, Some("wait"), false)
            .is_err()
    );
    c.ingest("source-1", &status, None, None, true).unwrap();
    assert!(c.log().unwrap().is_empty());
    c.ingest(
        "source-1",
        &example("event"),
        Some(&example("ask")),
        Some("live"),
        true,
    )
    .unwrap();
    assert_eq!(c.log().unwrap().len(), 1);
}
#[test]
fn reader_loss_preserves_identity() {
    let (_d, mut c) = open_core();
    let e = example("event");
    assert_eq!(
        c.ingest(
            "source-1",
            &e.clone().without("revision"),
            Some(&example("ask")),
            None,
            false
        ),
        Err(Error("stale"))
    );
    let s = c.snapshot(NOW).unwrap();
    let row = &s["items"].list()[0];
    assert_eq!(row["key"], key(&e));
    assert_eq!(row["freshness"].s(), "stale");
}
#[test]
fn only_exact_source_confirmation_settles() {
    let (_d, mut c) = open_core();
    let e = example("event")
        .with("kind", "answered")
        .with("payload", obj!())
        .with("id", "close");
    c.ingest(
        "source-1",
        &e.clone().with("id", "old").with("revision", 0),
        None,
        None,
        false,
    )
    .unwrap();
    assert_eq!(c.snapshot(NOW).unwrap()["items"].list().len(), 1);
    c.ingest("source-1", &e, None, None, false).unwrap();
    assert!(c.snapshot(NOW).unwrap()["items"].list().is_empty());
}

#[test]
fn a_hook_observation_without_a_connection_is_never_actionable() {
    let d = Scratch::new();
    let mut c = core(&d);
    assert_eq!(
        c.ingest(
            "source-1",
            &example("event"),
            Some(&example("ask")),
            None,
            false
        ),
        Err(Error("refused"))
    );
    assert!(c.snapshot(NOW).unwrap()["items"].list().is_empty());
}
