mod common;
use anteroom_core::{policy::Peer, views::extension, wake::Relay, *};
use common::*;
const READ: Peer = Peer::Reader("device-1");
fn envelope() -> V {
    example("relay-envelope").with("scope", "source-1")
}
#[test]
fn receipts_are_correlated_and_wakes_do_not_answer() {
    let (_d, c) = open_core();
    permissions(&c, "device-1", &["read"]);
    let mut queue = Relay::new(1);
    let stored = queue.enqueue(&c, READ, &envelope(), NOW).unwrap();
    assert!(
        queue
            .enqueue(
                &c,
                READ,
                &envelope()
                    .with("envelopeId", "other")
                    .with("receiptId", "other"),
                NOW
            )
            .is_err()
    );
    let displayed = queue
        .update(&c, READ, &stored.with("state", "displayed"), NOW)
        .unwrap();
    assert_eq!(
        queue.resume(&c, READ, "source-1", 1, NOW).unwrap(),
        std::slice::from_ref(&displayed)
    );
    let collected = displayed.with("state", "collected");
    for bad in [
        collected.clone().with("receiptId", "other"),
        collected.clone().with("sealedPayload", "other"),
    ] {
        assert!(queue.update(&c, READ, &bad, NOW).is_err());
    }
    assert_eq!(
        queue.update(&c, READ, &collected, NOW).unwrap()["cursor"].n(),
        3
    );
    assert!(
        queue
            .resume(&c, READ, "source-1", 3, NOW)
            .unwrap()
            .is_empty()
    );
    assert_eq!(c.db.winner("ask-1").unwrap(), V::Null);
    assert_eq!(c.log().unwrap().len(), 1);
    assert_eq!(queue.purge(LATE), 1);
}
#[test]
fn relay_denies_unknown_revoked_expired_and_commands() {
    let (_d, c) = open_core();
    permissions(&c, "device-1", &["read"]);
    let mut q = Relay::new(2);
    assert!(
        q.enqueue(&c, Peer::Reader("other"), &envelope(), NOW)
            .is_err()
    );
    assert!(
        q.enqueue(&c, READ, &envelope().with("command", "approve"), NOW)
            .is_err()
    );
    assert_eq!(
        q.enqueue(&c, READ, &envelope(), LATE),
        Err(Error("expired"))
    );
    let e = q.enqueue(&c, READ, &envelope(), NOW).unwrap();
    c.revoke(Peer::Admin, "device-1").unwrap();
    assert!(
        q.update(&c, READ, &e.with("state", "collected"), NOW)
            .is_err()
    );
    assert!(q.resume(&c, READ, "source-1", 0, NOW).is_err());
}
#[test]
fn offset_and_calendar_validation() {
    assert!(!wire::current(&"2029-01-01T01:00:00+01:00".into(), NOW).unwrap());
    assert!(wire::current(&"2030-02-30T01:00:00Z".into(), NOW).is_err());
    assert!(wire::current(&"tomorrow".into(), NOW).is_err());
}
#[test]
fn plain_brief_has_only_permitted_evidence() {
    let (_d, mut c) = open_core();
    permissions(&c, "device-1", &["read"]);
    let e = example("event");
    c.ingest(
        "source-1",
        &e.clone()
            .with("id", "stuck")
            .with("kind", "status")
            .with("occurrence", "other")
            .with("payload", obj!("state"=>"stuck")),
        None,
        None,
        false,
    )
    .unwrap();
    assert!(c.brief(READ, "other", NOW).is_err());
    let brief = c.brief(READ, "source-1", NOW).unwrap();
    assert_eq!(brief["stuck"].list()[0]["evidence"].s(), "stuck");
    assert_eq!(brief["waiting"].list()[0]["askId"].s(), "ask-1");
    assert!(brief["finished"].list().is_empty());
    c.ingest(
        "source-1",
        &e.with("id", "answered")
            .with("kind", "answered")
            .with("payload", obj!()),
        None,
        None,
        false,
    )
    .unwrap();
    let closed = c.brief(READ, "source-1", NOW).unwrap();
    assert_eq!(closed["finished"].list()[0]["evidence"].s(), "answered");
    assert!(closed["waiting"].list().is_empty());
}
#[test]
fn extension_is_data_only_and_cannot_expand_authority() {
    let m = obj!("version"=>1,"protocol"=>1,"id"=>"example","capabilities"=>vec![V::from("read")]);
    let entry = obj!("trusted"=>true,"withdrawn"=>false,"id"=>"example","digest"=>m.hash().unwrap(),"granted"=>vec![V::from("read")]);
    extension(&m, &entry, "read").unwrap();
    for purpose in ["decide", "admin", "deliver"] {
        assert!(extension(&m, &entry, purpose).is_err());
    }
    for invalid in [
        entry.clone().with("withdrawn", true),
        entry.clone().with("trusted", false),
        entry.clone().with("digest", "altered"),
    ] {
        assert!(extension(&m, &invalid, "read").is_err());
    }
    for invalid in [
        m.clone().with("protocol", 2),
        m.with("capabilities", vec![V::from("read"), V::from("admin")]),
    ] {
        assert!(
            extension(
                &invalid,
                &entry.clone().with("digest", invalid.hash().unwrap()),
                "read"
            )
            .is_err()
        );
    }
}
