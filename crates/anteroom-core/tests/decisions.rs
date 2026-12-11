mod common;
use anteroom_core::{
    policy::Peer,
    store::{AFTER, LAUNCH},
    *,
};
use common::*;
fn setup() -> (Scratch, Core, Fake) {
    let (d, c) = open_core();
    permissions(&c, "device-1", &["decide"]);
    (d, c, Fake::default())
}

#[test]
fn concurrent_screens_one_effect() {
    use std::sync::{Barrier, Mutex};
    let (_d, c, r) = setup();
    permissions(&c, "device-2", &["decide"]);
    let gate = Barrier::new(2);
    let owner = Mutex::new((c, r));
    std::thread::scope(|scope| {
        let callers = ["device-1", "device-2"].map(|id| {
            let d = decision()
                .with("caller", obj!("kind"=>"screen","deviceId"=>id))
                .with("operationId", id);
            let g = &gate;
            let core = &owner;
            scope.spawn(move || {
                g.wait();
                let mut state = core.lock().unwrap();
                let (c, r) = &mut *state;
                c.decide(Peer::Screen(id), &d.to_string(), NOW, r, "")
            })
        });
        let outcomes = callers.map(|t| t.join().unwrap());
        assert_eq!(outcomes.iter().filter(|o| o.is_ok()).count(), 1);
        assert!(outcomes.contains(&Err(Error("already answered"))));
    });
    let (_, r) = owner.into_inner().unwrap();
    assert_eq!(r.calls, 1);
    assert_eq!(r.link.as_deref(), Some("link"));
}
#[test]
fn identical_bytes_return_receipt() {
    let (_d, mut c, mut r) = setup();
    let raw = decision().to_string();
    let result = c.decide(SCREEN, &raw, NOW, &mut r, "").unwrap();
    assert_eq!(result["level"].s(), "picked up");
    assert_eq!(c.decide(SCREEN, &raw, NOW, &mut r, "").unwrap(), result);
    for altered in [format!(" {raw}"), raw.replace("blue", "green")] {
        assert_eq!(
            c.decide(SCREEN, &altered, NOW, &mut r, ""),
            Err(Error("refused"))
        );
    }
    assert_eq!(r.calls, 1);
    assert_eq!(c.log().unwrap().len(), 3);
}
#[test]
fn no_authority_from_caller_fields() {
    let (_d, mut c, mut r) = setup();
    let raw = decision().to_string();
    for peer in [
        Peer::Intake("device-1"),
        Peer::Admin,
        Peer::Reader("device-1"),
        Peer::Replica("device-1"),
        Peer::Screen("unknown"),
    ] {
        assert_eq!(c.decide(peer, &raw, NOW, &mut r, ""), Err(Error("refused")));
    }
    assert!(c.breaker(SCREEN, false).is_err());
    c.breaker(Peer::Admin, true).unwrap();
    assert!(c.decide(SCREEN, &raw, NOW, &mut r, "").is_err());
    c.breaker(Peer::Admin, false).unwrap();
    c.revoke(Peer::Admin, "device-1").unwrap();
    assert!(c.decide(SCREEN, &raw, NOW, &mut r, "").is_err());
    assert_eq!(r.calls, 0);
}
#[test]
fn stale_and_unoffered_choices_cannot_win() {
    let (_d, mut c, mut r) = setup();
    let d = decision();
    for bad in [
        d.clone()
            .with("target", d["target"].clone().with("revision", 2)),
        d.clone()
            .with("decision", d["decision"].clone().with("choice", "other")),
    ] {
        assert!(c.decide(SCREEN, &bad.to_string(), NOW, &mut r, "").is_err());
    }
    assert_eq!(
        c.decide(SCREEN, &d.to_string(), LATE, &mut r, ""),
        Err(Error("expired"))
    );
    assert_eq!(c.db.winner("ask-1").unwrap(), V::Null);
    assert_eq!(r.calls, 0);
}
#[test]
fn claim_before_mailbox() {
    let (d, mut c, mut r) = setup();
    assert_eq!(
        c.decide(SCREEN, &decision().to_string(), NOW, &mut r, AFTER),
        Err(Error("crash"))
    );
    drop(c);
    let c = core(&d);
    assert_eq!(
        c.reconcile("operation-1", &r).unwrap()["level"].s(),
        "recorded"
    );
    assert_eq!(r.calls, 0);
    assert_eq!(c.db.winner("ask-1").unwrap().s(), "blue");
}
#[test]
fn unknown_until_read_only_proof() {
    let (d, mut c, mut r) = setup();
    assert_eq!(
        c.decide(SCREEN, &decision().to_string(), NOW, &mut r, LAUNCH),
        Err(Error("crash"))
    );
    drop(c);
    let c = core(&d);
    r.level = "";
    assert_eq!(c.reconcile("operation-1", &r), Err(Error("unknown")));
    for level in ["rung", "picked up", "reply seen"] {
        r.level = level;
        if level == "reply seen" {
            assert_eq!(c.reconcile("operation-1", &r), Err(Error("refused")));
            r.ceiling = level;
        }
        assert_eq!(c.reconcile("operation-1", &r).unwrap()["level"].s(), level);
    }
    assert_eq!(r.calls, 1);
}
#[test]
fn prelaunch_refusal_is_known() {
    let (_d, mut c, mut r) = setup();
    r.busy = true;
    assert_eq!(
        c.decide(SCREEN, &decision().to_string(), NOW, &mut r, ""),
        Err(Error("refused"))
    );
    assert_eq!(c.receipt("operation-1").unwrap()["state"].s(), "refused");
    assert_eq!(r.calls, 0);
}
