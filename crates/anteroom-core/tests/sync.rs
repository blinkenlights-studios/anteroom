mod common;
use anteroom_core::{policy::Peer, sync::Companion, *};
use common::*;
fn copy() -> (Scratch, Core) {
    let d = Scratch::new();
    let c = Core::open(&d.0, "replica").unwrap();
    (d, c)
}
#[test]
fn ordered_batches_duplicates_and_empty() {
    let (_d, c) = copy();
    let first = flow("sync", 0);
    let next = flow("sync", 1);
    let owner = "core-1";
    c.apply_copy(owner, &first, true).unwrap();
    c.apply_copy(owner, &next, false).unwrap();
    c.apply_copy(owner, &first, false).unwrap();
    let keep = next
        .with("items", Vec::<V>::new())
        .with("events", Vec::<V>::new());
    c.apply_copy(owner, &keep, false).unwrap();
    let s = c.union(&[owner], NOW).unwrap();
    assert_eq!(s["cursor"][owner].n(), 2);
    assert_eq!(s["items"].list().len(), 1);
    assert!(c.detail(&key(&example("event")), 1, NOW).is_err());
    assert!(c.apply_copy(owner, &keep.with("cursor", 6), false).is_err());
    assert_eq!(
        c.union(&[owner], NOW).unwrap()["items"].list()[0]["freshness"].s(),
        "stale"
    );
}
#[test]
fn gap_and_malformed_retain_prefix_until_full_reload() {
    let (_d, c) = copy();
    let owner = "core-1";
    let first = flow("sync", 0);
    c.apply_copy(owner, &first, true).unwrap();
    for bad in [
        "wrong-owner",
        "wrong-item-revision",
        "unbound-item",
        "duplicate-event-id",
        "cursor-mismatch",
        "empty-events-with-item",
    ] {
        assert!(
            c.apply_copy(
                owner,
                &example(&format!("invalid/sync-message-semantic-{bad}")),
                false
            )
            .is_err()
        );
    }
    c.apply_copy(owner, &first, true).unwrap();
    let gap = flow("sync", 1)
        .with(
            "events",
            vec![
                flow("sync", 1)["events"].list()[0]
                    .clone()
                    .with("ownerSequence", 3),
            ],
        )
        .with("cursor", 3);
    assert_eq!(c.apply_copy(owner, &gap, false), Err(Error("stale")));
    assert_eq!(c.replica(owner).unwrap()["cursor"].n(), 1);
    assert!(c.apply_copy(owner, &flow("sync", 1), false).is_err());
    c.apply_copy(owner, &first, true).unwrap();
    assert_eq!(
        c.union(&[owner], NOW).unwrap()["items"].list()[0]["freshness"].s(),
        "fresh"
    );
}
#[test]
fn independent_cursors_and_conflict() {
    let (_d, c) = open_core();
    let first = flow("sync", 0);
    let remote = first.clone().with("owner", "other").with(
        "events",
        vec![first["events"].list()[0].clone().with("owner", "other")],
    );
    c.apply_copy("other", &remote, true).unwrap();
    let s = c.union(&["other"], NOW).unwrap();
    assert_eq!(s["cursor"]["other"].n(), 1);
    assert_eq!(s["cursor"]["core-1"].n(), 1);
    assert_eq!(c.health("source-1"), Err(Error("contested")));
}
#[test]
fn pairing_and_revocation() {
    let (_d, c) = open_core();
    let dev = example("device");
    c.invite(Peer::Admin, "old", NOW).unwrap();
    assert!(c.pair("old", &dev, NOW).is_err());
    c.invite(Peer::Admin, "new", LATE).unwrap();
    c.pair("new", &dev, NOW).unwrap();
    assert!(c.pair("new", &dev, NOW).is_err());
    let grant = example("grant-and-policy")
        .with("target", "source-1")
        .with("destination", "core-1");
    c.grant(Peer::Admin, "device-1", "read", &grant).unwrap();
    let peer = Peer::Replica("device-1");
    let msg = example("transport")
        .without("envelopeId")
        .without("envelopeVersion")
        .with("role", "core-to-core")
        .with("transportKind", "remote")
        .with("grantId", "read/source-1")
        .with("payload", obj!("cursor"=>0));
    assert_eq!(
        c.export(peer, &msg, "source-1", NOW).unwrap()["items"]
            .list()
            .len(),
        1
    );
    assert!(
        c.export(peer, &msg.clone().with("action", "change"), "source-1", NOW)
            .is_err()
    );
    c.revoke(Peer::Admin, "device-1").unwrap();
    assert!(c.export(peer, &msg, "source-1", NOW).is_err());
    assert!(c.register(Peer::Admin, &dev).is_err());
}
#[test]
fn terminal_first_or_revoked_after_queue() {
    for revoke in [false, true] {
        let (_d, mut c) = open_core();
        permissions(&c, "device-1", &["decide"]);
        let phone = Scratch::new();
        let client = Companion::open(&phone.0).unwrap();
        client.cache("core-1", &c.snapshot(NOW).unwrap()).unwrap();
        client.queue("core-1", &decision().to_string()).unwrap();
        drop(client);
        if revoke {
            c.revoke(Peer::Admin, "device-1").unwrap();
        } else {
            c.ingest(
                "source-1",
                &example("event")
                    .with("kind", "answered")
                    .with("payload", obj!())
                    .with("id", "terminal"),
                None,
                None,
                false,
            )
            .unwrap();
        }
        let client = Companion::open(&phone.0).unwrap();
        let mut route = Fake::default();
        assert_eq!(client.cached("core-1").unwrap()["items"].list().len(), 1);
        let result = client
            .flush("operation-1", "core-1", NOW, |raw| {
                c.decide(SCREEN, raw, NOW, &mut route, "")
            })
            .unwrap();
        assert_eq!(
            result["state"].s(),
            if revoke {
                "refused"
            } else {
                "already answered"
            }
        );
        assert_eq!(route.calls, 0);
    }
}
#[test]
fn uncertain_outbox_never_retries() {
    let d = Scratch::new();
    let c = Companion::open(&d.0).unwrap();
    c.queue("core-1", &decision().to_string()).unwrap();
    assert_eq!(
        c.flush("operation-1", "core-1", NOW, |_| Err(Error("unknown"))),
        Err(Error("unknown"))
    );
    assert!(c.flush("operation-1", "core-1", NOW, |_| panic!()).is_err());
    c.reconcile("operation-1", "core-1", &example("delivery-level"))
        .unwrap();
    assert_eq!(
        c.flush("operation-1", "core-1", NOW, |_| panic!()).unwrap()["state"].s(),
        "receipt"
    );
}

#[test]
fn delayed_closure_does_not_retire_the_current_revision() {
    let (_d, c) = copy();
    c.apply_copy("core-1", &flow("sync", 0), true).unwrap();
    let closure = example("event")
        .with("kind", "answered")
        .with("ownerSequence", 2)
        .with("id", "old")
        .with("revision", 0)
        .with("payload", obj!());
    let batch = flow("sync", 1)
        .with("events", vec![closure])
        .with("items", Vec::<V>::new());
    c.apply_copy("core-1", &batch, false).unwrap();
    let s = c.union(&["core-1"], NOW).unwrap();
    assert_eq!(s["items"].list().len(), 1);
    assert_eq!(s["cursor"]["core-1"].n(), 2);
}
