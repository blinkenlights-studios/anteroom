mod common;
use anteroom_core::{adapters::*, delivery::Route, drafts::*, *};
use common::*;
use std::{path::Path, time::Duration};

fn card() -> V {
    obj!("ask"=>example("ask"),"occurrence"=>"ask-1","kind"=>"decision","checked"=>true,"lookup"=>true,"complete"=>true)
}
fn read(cards: Vec<V>, cursor: i64) -> V {
    obj!("version"=>1,"cursor"=>cursor,"complete"=>true,"cards"=>cards)
}
fn setup() -> (Scratch, Core) {
    let dir = Scratch::new();
    let c = core(&dir);
    permissions(&c, "device-1", &["decide"]);
    c.start_reader("source-1", 0).unwrap();
    (dir, c)
}
#[test]
fn source_changes_are_atomic() {
    let (_d, mut c) = setup();
    let first = read(vec![card()], 1);
    assert!(c.start_reader("source-1", 1).is_err());
    c.refresh("source-1", &first).unwrap();
    c.refresh("source-1", &first).unwrap();
    assert_eq!(c.log().unwrap().len(), 1);
    for invalid in [
        first.clone().with("complete", false),
        first.clone().with("version", 0),
        read(vec![card(), card()], 2),
        read(vec![card().with("occurrence", "-bad")], 2),
    ] {
        assert!(c.refresh("source-1", &invalid).is_err());
        assert_eq!(
            c.snapshot(NOW).unwrap()["items"].list()[0]["freshness"].s(),
            "stale"
        );
        assert_eq!(c.db.get("reader/source-1").unwrap()["cursor"].n(), 1);
    }
    let next = card().with("occurrence", "new").with(
        "ask",
        example("ask").with("revision", 2).with("id", "ask-2"),
    );
    c.refresh("source-1", &read(vec![next], 2)).unwrap();
    let mut route = Fake::default();
    assert_eq!(
        c.decide(SCREEN, &decision().to_string(), NOW, &mut route, ""),
        Err(Error("superseded"))
    );
    assert_eq!(route.calls, 0);
    let snap = c.snapshot(NOW).unwrap();
    assert_eq!(snap["items"].list().len(), 1);
    assert_eq!(snap["items"].list()[0]["askId"].s(), "ask-2");
    c.refresh("source-1", &read(vec![], 3)).unwrap();
    assert!(c.snapshot(NOW).unwrap()["items"].list().is_empty());
}
#[test]
fn incomplete_cards_are_read_only() {
    for item in [
        card().with("checked", false),
        card().with("lookup", false),
        card().with("kind", "unrecognized"),
        card().with("complete", false),
    ] {
        let (_d, mut c) = setup();
        assert!(render(&item)["openInSource"].yes());
        assert!(render(&item)["actions"].list().is_empty());
        c.refresh("source-1", &read(vec![item], 1)).unwrap();
        let mut route = Fake::default();
        assert_eq!(
            c.decide(SCREEN, &decision().to_string(), NOW, &mut route, ""),
            Err(Error("refused"))
        );
        assert_eq!(route.calls, 0);
    }
}
#[test]
fn command_is_bounded() {
    let exe = Path::new("/usr/bin/printf");
    let wait = Duration::from_secs(1);
    let data = read(vec![card()], 1);
    let result = command_read(exe, &["%s", &data.to_string()], 4096, wait).unwrap();
    assert_eq!(result, data);
    assert!(command_read(exe, &["%100000d", "0"], 64, wait).is_err());
    assert!(command_read(Path::new("printf"), &[], 64, wait).is_err());
    assert!(
        command_read(
            Path::new("/usr/bin/sleep"),
            &["5"],
            64,
            Duration::from_millis(10)
        )
        .is_err()
    );
}
#[test]
fn undeclared_control_and_reads() {
    let manifest = example("adapter");
    for name in ["control", "sends", "unknown"] {
        assert!(capability(&manifest, name).is_err());
    }
    assert!(capability(&manifest, "signals").is_ok());
    for name in ["codex", "acp", "mcp", "http", "antigravity", "connector"] {
        let reader = manifest
            .clone()
            .with("source", name)
            .with("capabilities", vec![V::from("signals")]);
        assert!(capability(&reader, "asks").is_err());
    }
}
#[test]
fn voice_binds_editable_text_and_never_sends() {
    let mut host = Voice::default();
    let begin = flow("voice", 0);
    let end = flow("voice", 1);
    let mut d = flow("voice", 2).with("text", "original");
    for stop in [
        begin.clone().with("kind", "cancel"),
        begin.clone().with("kind", "error").with("error", "lost"),
    ] {
        host.apply(&begin, &mut d).unwrap();
        host.apply(&stop, &mut d).unwrap();
        assert!(host.apply(&end, &mut d).is_err());
        assert_eq!(d["text"].s(), "original");
    }
    host.apply(&begin, &mut d).unwrap();
    let mut stale = d.clone().with("revision", 2);
    assert!(host.apply(&end, &mut stale).is_err());
    assert_eq!(stale["text"].s(), "original");
    host.apply(&end, &mut d).unwrap();
    assert_eq!(d["text"], end["text"]);
    assert!(!d["reviewed"].yes());
}
fn reply(d: V) -> String {
    obj!("version"=>1,"operationId"=>"reply-1","draft"=>d).to_string()
}
#[test]
fn exact_reply_and_review_hash() {
    let (_d, mut c) = open_core();
    permissions(&c, "device-1", &["reply"]);
    let mut route = Fake::default();
    let d = reviewed(&flow("intake", 3)).unwrap();
    for changed in [
        d.clone().with("text", "edited"),
        d.clone().with("choice", "green"),
        d.clone().with("reviewed", false),
    ] {
        assert!(
            c.send_draft(SCREEN, &reply(changed), NOW, &mut route)
                .is_err()
        );
    }
    c.send_draft(SCREEN, &reply(d), NOW, &mut route).unwrap();
    let record = c.mailbox.read("reply-1").unwrap();
    assert_eq!(
        record["record"]["sourceContext"]["answers"]["choice"].s(),
        "blue"
    );
    assert_eq!(record["record"]["target"]["returnPath"].s(), "request-1");
    assert_eq!(route.link.as_deref(), Some("link"));
    assert_eq!(route.calls, 1);
}
#[test]
fn follow_up_requires_idle_empty_exact_pane() {
    struct Pane {
        idle: bool,
        empty: bool,
        calls: usize,
    }
    impl Route for Pane {
        fn ceiling(&self) -> &str {
            "rung"
        }
        fn verify(&self, op: &V) -> Result<()> {
            require(
                self.idle && self.empty && op["target"]["session"].s() == "session-1",
                "refused",
            )
        }
        fn send(&mut self, _: &V, _: Option<&str>) -> Result<V> {
            self.calls += 1;
            self.lookup("")
        }
        fn lookup(&self, _: &str) -> Result<V> {
            Ok(delivery::proof("rung", "pane activated"))
        }
    }
    for (idle, empty) in [(true, false), (false, true), (true, true)] {
        let dir = Scratch::new();
        let mut c = core(&dir);
        permissions(&c, "device-1", &["follow-up"]);
        let mut pane = Pane {
            idle,
            empty,
            calls: 0,
        };
        let d = flow("delivery", 0);
        assert!(
            c.send_draft(
                SCREEN,
                &reply(reviewed(&d.clone().with("session", "other")).unwrap()),
                NOW,
                &mut pane
            )
            .is_err()
        );
        assert_eq!(
            c.send_draft(SCREEN, &reply(reviewed(&d).unwrap()), NOW, &mut pane)
                .is_ok(),
            idle && empty
        );
        assert_eq!(pane.calls, usize::from(idle && empty));
    }
}
#[test]
fn create_lost_receipt_is_read_back() {
    struct Provider(usize);
    impl Route for Provider {
        fn ceiling(&self) -> &str {
            "picked up"
        }
        fn verify(&self, _: &V) -> Result<()> {
            Ok(())
        }
        fn send(&mut self, _: &V, _: Option<&str>) -> Result<V> {
            self.0 += 1;
            Err(Error("lost"))
        }
        fn lookup(&self, id: &str) -> Result<V> {
            Ok(obj!("commandId"=>id,"itemId"=>"created-1"))
        }
    }
    let d = Scratch::new();
    let c = core(&d);
    permissions(&c, "device-1", &["reply"]);
    let mut p = Provider(0);
    let preview = obj!("destination"=>"source-1","account"=>"account-1","revision"=>1,"fields"=>obj!("title"=>"Review"));
    let req = obj!("version"=>1,"actor"=>"person","commandId"=>"cmd","preview"=>&preview);
    assert!(c.create_task(SCREEN, &req, &preview, NOW, &mut p).is_err());
    permissions(&c, "device-1", &["create"]);
    assert_eq!(
        c.create_task(
            SCREEN,
            &req,
            &preview.clone().with("revision", 2),
            NOW,
            &mut p
        ),
        Err(Error("superseded"))
    );
    assert_eq!(
        c.create_task(SCREEN, &req, &preview, NOW, &mut p),
        Err(Error("unknown"))
    );
    assert_eq!(
        c.create_task(SCREEN, &req, &preview, NOW, &mut p).unwrap()["itemId"].s(),
        "created-1"
    );
    assert_eq!(p.0, 1);
}

#[test]
fn restart_requires_a_new_complete_read_and_one_writer() {
    let (d, mut c) = setup();
    let initial = read(vec![card()], 1);
    c.refresh("source-1", &initial).unwrap();
    assert!(matches!(
        Core::open(&d.0, "core-1"),
        Err(Error("contested"))
    ));
    drop(c);
    let mut reopened = core(&d);
    let key = key(&example("event"));
    assert_eq!(reopened.detail(&key, 1, NOW), Err(Error("stale")));
    reopened.refresh("source-1", &initial).unwrap();
    assert!(reopened.detail(&key, 1, NOW).is_ok());
    assert_eq!(reopened.log().unwrap().len(), 1);
}
#[test]
fn release_undo_and_explicit_action_confirmation() {
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let end = start + Duration::from_secs(3);
    let (_d, mut c) = open_core();
    permissions(&c, "device-1", &["reply"]);
    let mut route = Fake::default();
    let mut d = flow("intake", 3).without("choice").with("fieldId", "reply");
    let binding = obj!("fieldId"=>"reply","fieldVersion"=>1,"session"=>"session-1","recipient"=>"source-1","askId"=>"ask-1","occurrence"=>"ask-1");
    let mut voice = Voice::default();
    voice
        .apply(&flow("voice", 0).with("binding", &binding), &mut d)
        .unwrap();
    voice
        .apply(&flow("voice", 1).with("binding", binding), &mut d)
        .unwrap();
    let mut host = PushToTalk::default();
    host.release_message(&d, start).unwrap();
    assert!(
        host.due(&d, end - Duration::from_millis(1))
            .unwrap()
            .is_none()
    );
    host.undo();
    assert!(host.due(&d, end).unwrap().is_none());
    host.release_message(&d, start).unwrap();
    assert_eq!(
        host.due(&d.clone().with("text", "changed"), end),
        Err(Error("superseded"))
    );
    assert!(host.due(&d, end).unwrap().is_none());
    assert_eq!(route.calls, 0);
    host.release_message(&d, start).unwrap();
    let draft = host.due(&d, end).unwrap().unwrap();
    c.send_draft(SCREEN, &reply(draft), NOW, &mut route)
        .unwrap();
    assert_eq!(route.calls, 1);
    assert!(host.due(&d, end).unwrap().is_none());
    assert!(host.release_message(&flow("intake", 3), start).is_err());
    let action = decision();
    host.release_action(&action).unwrap();
    assert!(host.due(&action, end).unwrap().is_none());
    assert!(
        host.confirm(&action.clone().with("operationId", "changed"))
            .is_err()
    );
    host.release_action(&action).unwrap();
    assert_eq!(host.confirm(&action).unwrap(), action);
    assert!(host.confirm(&action).is_err());
}
