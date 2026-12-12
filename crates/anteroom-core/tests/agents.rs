mod common;
use anteroom_core::{agents::Roster, policy::Peer, *};
use common::*;

fn config() -> V {
    obj!("version"=>1,"chief"=>"mate","agents"=>obj!("crew"=>obj!("task"=>"T-1"),"reviewer"=>obj!("session"=>"work"),"mate"=>obj!("route"=>"say"),"other"=>obj!("route"=>"say")),
        "goals"=>obj!("atlas"=>obj!("members"=>vec!["crew".into(),"reviewer".into()],"until"=>"2030-01-01T00:00:00Z","maxTurns"=>2,"maxMessages"=>3)))
}
fn setup() -> (Scratch, Core, Roster) {
    let d = Scratch::new();
    let c = core(&d);
    c.breaker(Peer::Admin, false).unwrap();
    let r = c.roster(Peer::Admin, &config()).unwrap();
    (d, c, r)
}
fn msg() -> V {
    example("agent-message")
}
fn reply() -> V {
    msg()
        .with("from", "reviewer")
        .with("id", "answer")
        .with("kind", "finding")
        .with("replyTo", "request-1")
        .with("to", obj!("agent"=>"crew"))
}
#[test]
fn blocked_steer_respects_retry_times_and_stops() {
    let (d, c, _) = setup();
    let mut cfg = config();
    let agents = cfg["agents"]
        .clone()
        .with("reviewer", obj!("route"=>"steer","task"=>"T-1"));
    cfg = cfg.with("agents", agents);
    let r = c.roster(Peer::Admin, &cfg).unwrap();
    let id = "request-1";
    c.post(&r, "crew", &msg(), NOW).unwrap();
    c.block_steer(&r, id, NOW).unwrap();
    drop(c);
    let c = core(&d);
    let r = c.roster(Peer::Admin, &cfg).unwrap();
    let receipt = c.post(&r, "crew", &msg(), NOW).unwrap();
    assert_eq!(receipt["delivery"].s(), "blocked");
    assert!(!receipt.has("route") && !receipt.has("retryAt"));
    let events = c.log().unwrap().len();
    let screen = c.screen_thread(&r, "atlas").unwrap();
    let pending = receipt
        .with("answered", false)
        .with("answerId", V::Null)
        .with("answerBody", V::Null);
    assert_eq!(screen["messages"].list(), &[pending]);
    assert_eq!(c.log().unwrap().len(), events);
    assert!(c.screen_thread(&r, "missing").is_err());
    let at = |s: i32| format!("2029-01-01T00:{:02}:{:02}Z", s / 60, s % 60);
    for due in [3, 9, 21, 45, 93, 153, 213] {
        assert!(c.pending_messages(&r, &at(due - 1)).unwrap().is_empty());
        assert!(c.mark_launch(&r, id, &at(due - 1)).is_err());
        assert_eq!(c.pending_messages(&r, &at(due)).unwrap().len(), 1);
        c.block_steer(&r, id, &at(due)).unwrap();
    }
    let picked = c.read_thread(&r, "reviewer", "atlas", &at(214)).unwrap();
    assert!(picked["messages"].list()[0]["pickedUp"].yes());
    assert!(c.pending_messages(&r, &at(273)).unwrap().is_empty());

    let next = msg().with("id", "next");
    c.post(&r, "crew", &next, &at(274)).unwrap();
    c.block_steer(&r, "next", &at(274)).unwrap();
    c.mark_launch(&r, "next", &at(277)).unwrap();
    assert!(c.block_steer(&r, "next", &at(280)).is_err());
    assert!(c.pending_messages(&r, &at(400)).unwrap().is_empty());
    assert_eq!(
        c.post(&r, "crew", &next, &at(400)).unwrap()["delivery"].s(),
        "unknown"
    );

    let short = msg().with("id", "short").with("expiresAt", at(404));
    c.post(&r, "crew", &short, &at(400)).unwrap();
    c.block_steer(&r, "short", &at(400)).unwrap();
    assert_eq!(c.pending_messages(&r, &at(403)).unwrap().len(), 1);
    assert!(c.pending_messages(&r, &at(404)).unwrap().is_empty());
}
#[test]
fn durable_dispatch_and_independent_receipts() {
    let (d, c, r) = setup();
    let receipt = c.post(&r, "crew", &msg(), NOW).unwrap();
    assert_eq!(receipt["delivery"].s(), "recorded");
    assert_eq!(c.post(&r, "crew", &msg(), NOW).unwrap(), receipt);
    assert!(
        c.post(&r, "crew", &msg().with("body", "changed"), NOW)
            .is_err()
    );
    drop(c);
    let c = core(&d);
    assert_eq!(c.pending_messages(&r, NOW).unwrap().len(), 1);
    c.mark_launch(&r, "request-1", NOW).unwrap();
    drop(c);
    let c = core(&d);
    assert!(c.pending_messages(&r, NOW).unwrap().is_empty());
    assert!(c.mark_launch(&r, "request-1", NOW).is_err());
    let t = c.read_thread(&r, "mate", "atlas", NOW).unwrap();
    let entry = &t["messages"].list()[0];
    assert_eq!(entry["delivery"].s(), "unknown");
    assert!(!entry["pickedUp"].yes());
    let t = c.read_thread(&r, "reviewer", "atlas", NOW).unwrap();
    assert!(t["messages"].list()[0]["pickedUp"].yes());
    assert!(!t["messages"].list()[0].has("answer"));
    c.post(&r, "reviewer", &reply(), NOW).unwrap();
    assert_eq!(
        c.post(&r, "crew", &msg(), NOW).unwrap()["answer"].s(),
        "answer"
    );
    assert_eq!(c.log().unwrap().len(), 5);
}
#[test]
fn answer_state_follows_the_original_request_across_restart() {
    let (d, c, r) = setup();
    c.post(&r, "crew", &msg(), NOW).unwrap();
    c.post(
        &r,
        "crew",
        &msg().with("id", "other").with("kind", "commission"),
        NOW,
    )
    .unwrap();
    c.read_thread(&r, "reviewer", "atlas", NOW).unwrap();
    let finding = reply().with("body", "Take the north trail.\nMeet at the café.");
    c.post(&r, "reviewer", &finding, NOW).unwrap();
    drop(c);
    let c = core(&d);
    let thread = c.read_thread(&r, "crew", "atlas", NOW).unwrap();
    let rows = thread["messages"].list();
    assert_eq!(rows[0]["message"], msg());
    assert_eq!(rows[0]["answered"], V::Bool(true));
    assert_eq!(rows[0]["answerId"], rows[0]["answer"]);
    assert_eq!(rows[0]["answerId"], finding["id"]);
    assert_eq!(rows[0]["answerBody"], finding["body"]);
    assert_eq!(rows[2]["message"], finding);
    assert!(rows[1]["pickedUp"].yes());
    assert_eq!(rows[1]["answered"], V::Bool(false));
    assert!(rows[1].has("answerId") && rows[1]["answerId"] == V::Null);
    assert!(rows[1].has("answerBody") && rows[1]["answerBody"] == V::Null);
    assert_eq!(c.screen_thread(&r, "atlas").unwrap(), thread);
}
#[test]
fn authority_and_pinned_chief() {
    let (_d, c, r) = setup();
    for sender in ["reviewer", "other", "president"] {
        assert!(c.post(&r, sender, &msg(), NOW).is_err());
    }
    assert!(c.read_thread(&r, "other", "atlas", NOW).is_err());
    assert!(c.post(&r, "reviewer", &reply(), NOW).is_err());
    assert!(
        c.post(&r, "crew", &msg().with("to", obj!("goal"=>"other")), NOW)
            .is_err()
    );
    assert!(
        c.post(
            &r,
            "crew",
            &msg().with("to", obj!("agent"=>"president")),
            NOW
        )
        .is_err()
    );
    let commission = msg().with("kind", "commission");
    c.post(&r, "crew", &commission, NOW).unwrap();
    let r = c
        .roster(Peer::Admin, &config().with("chief", "other"))
        .unwrap();
    let roster = r.screen_roster();
    assert_eq!(roster["chief"].s(), "other");
    assert_eq!(roster["goals"].list()[0]["chief"].s(), "mate");
    assert!(c.read_thread(&r, "other", "atlas", NOW).is_err());
    let t = c.read_thread(&r, "mate", "atlas", NOW).unwrap();
    assert_eq!(t["messages"].list()[0]["message"], commission);
    let mut cfg = config();
    cfg = cfg.clone().with(
        "agents",
        cfg["agents"]
            .clone()
            .with("reviewer", obj!("session"=>"changed")),
    );
    let changed = c.roster(Peer::Admin, &cfg).unwrap();
    assert!(c.pending_messages(&changed, NOW).unwrap().is_empty());
    c.breaker(Peer::Admin, true).unwrap();
    assert!(c.mark_launch(&r, "request-1", NOW).is_err());
}
#[test]
fn restart_cannot_extend_a_goal_or_reset_its_limits() {
    let (d, c, r) = setup();
    let long = msg().with("expiresAt", LATE);
    c.post(&r, "crew", &long, NOW).unwrap();
    drop(c);

    let c = core(&d);
    let cfg = config();
    for (field, value) in [
        ("until", V::from(LATE)),
        ("maxTurns", 3.into()),
        ("maxMessages", 4.into()),
    ] {
        let changed = cfg["goals"]["atlas"].clone().with(field, value);
        assert!(
            c.roster(
                Peer::Admin,
                &cfg.clone().with("goals", obj!("atlas"=>changed))
            )
            .is_err()
        );
    }
    let r = c.roster(Peer::Admin, &cfg).unwrap();
    let until = cfg["goals"]["atlas"]["until"].s();
    assert_eq!(c.pending_messages(&r, NOW).unwrap().len(), 1);
    assert!(c.pending_messages(&r, until).unwrap().is_empty());
    let t = c.read_thread(&r, "reviewer", "atlas", until).unwrap();
    assert_eq!(t["messages"].list()[0]["message"], long);
    assert!(!t["messages"].list()[0]["pickedUp"].yes());
    assert_eq!(
        c.post(&r, "crew", &long.with("id", "late"), until),
        Err(Error("expired"))
    );
}
#[test]
fn budgets_expiry_and_reply_binding() {
    let (_d, c, r) = setup();
    assert_eq!(c.post(&r, "crew", &msg(), LATE), Err(Error("expired")));
    c.post(&r, "crew", &msg(), NOW).unwrap();
    assert!(c.pending_messages(&r, LATE).unwrap().is_empty());
    assert!(
        c.mark_launch(&r, "request-1", "2029-07-01T00:00:00Z")
            .is_err()
    );
    assert!(
        c.post(
            &r,
            "reviewer",
            &reply().with("to", obj!("agent"=>"mate")),
            NOW
        )
        .is_err()
    );
    c.post(&r, "reviewer", &reply(), NOW).unwrap();
    assert_eq!(
        c.post(&r, "crew", &msg().with("id", "turn"), NOW),
        Err(Error("turn cap"))
    );
    let summary = reply()
        .without("replyTo")
        .with("id", "summary")
        .with("to", obj!("goal"=>"atlas"));
    c.post(&r, "reviewer", &summary, NOW).unwrap();
    assert_eq!(
        c.post(&r, "reviewer", &summary.with("id", "extra"), NOW),
        Err(Error("message cap"))
    );
    assert_eq!(
        c.read_thread(&r, "mate", "atlas", NOW).unwrap()["messages"]
            .list()
            .len(),
        3
    );
}
