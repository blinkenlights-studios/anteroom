mod common;
use anteroom_core::{store::*, *};
use common::*;

fn run(name: &str) {
    let scenario = fixture(&format!("contracts/storage-scenarios/{name}"));
    check("storage-scenario", &scenario).unwrap();
    let dir = Scratch::new();
    let mut db = Store::open(&dir.0).unwrap();
    let mut mailbox = FileMailbox::open(&dir.0).unwrap();
    let mut clock = NOW;
    let (mut owner, mut ask, mut op) = ("", "", "");
    let mut wakes = 0;
    for step in scenario["steps"].list() {
        if step.has("at") {
            assert!(clock <= step["at"].s());
            clock = step["at"].s();
        }
        let args = &step["arguments"];
        let fail = step["failpoint"].s();
        let expected = &step["expected"];
        let outcome = match step["operation"].s() {
            "append-event" => {
                owner = args["event"]["owner"].s();
                db.append(&args["event"], fail)
            }
            "read-journal" => {
                owner = args["owner"].s();
                db.events(owner).map(|_| ())
            }
            "write-snapshot" => db.snapshot(&args["snapshot"], fail),
            "open-ask" => {
                ask = args["ask"]["id"].s();
                db.open_ask(&args["ask"])
            }
            "answer-ask" => db.answer(args["askId"].s(), args["choice"].s(), clock),
            "record-operation" => {
                op = args["record"]["id"].s();
                mailbox.record(&args["record"], fail)
            }
            "wake" => mailbox.wake(args["operationId"].s(), fail),
            "reconcile" => mailbox.reconcile(args["operationId"].s()).map(|_| ()),
            "inspect" if db.stale(owner).unwrap() => Err(Error("stale")),
            "inspect" => Ok(()),
            other => panic!("unsupported operation {other}"),
        };
        assert_eq!(
            outcome.err().map_or("ok", |e| e.0),
            expected["outcome"].s(),
            "{name}"
        );
        if expected.has("eventIds") {
            let ids = db
                .events(owner)
                .unwrap()
                .into_iter()
                .map(|e| e["id"].clone())
                .collect::<Vec<_>>();
            assert_eq!(ids, expected["eventIds"].list());
        }
        if expected.has("answer") {
            assert_eq!(db.winner(ask).unwrap(), expected["answer"]);
        }
        if expected.has("snapshot") {
            assert_eq!(db.get("snapshot").unwrap(), expected["snapshot"]);
        }
        if expected.has("operationId") {
            assert_eq!(
                mailbox.read(op).unwrap()["record"]["id"],
                expected["operationId"]
            );
        }
        for k in ["externalCalls", "wakeUps"] {
            if expected.has(k) {
                assert_eq!((wakes + mailbox.wakes) as i64, expected[k].n());
            }
        }
        if step["reopen"].yes() {
            wakes += mailbox.wakes;
            db = Store::open(&dir.0).unwrap();
            mailbox = FileMailbox::open(&dir.0).unwrap();
        }
    }
}
macro_rules! cases {($($test:ident),*)=>{$(#[test]fn $test(){run(&stringify!($test).replace('_',"-"));})*}}
cases!(
    changed_operation,
    clean_restart,
    durable_before_call,
    expired_answer,
    first_answer,
    journal_replay_gap,
    mailbox_crash,
    mailbox_reconcile,
    snapshot_failure
);

#[test]
fn wire_round_trip_and_rejection() {
    let v = obj!("text"=>"λ\n\0🙂\"\\\r","nested"=>vec![true.into(),V::Null]);
    assert_eq!(parse(&v.to_string()).unwrap(), v);
    assert!(parse("{").is_err());
    assert!(check("ask", &example("invalid/ask-semantic-duplicate-option-id")).is_err());
    assert!(check("event", &example("event").with("version", 2)).is_err());
}
#[test]
fn no_wake_route_does_not_launch_twice() {
    let d = Scratch::new();
    let m = FileMailbox::open(&d.0).unwrap();
    let op = example("operation");
    m.record(&op, "").unwrap();
    assert!(m.launch(op["id"].s()).unwrap());
    let m = FileMailbox::open(&d.0).unwrap();
    m.record(&op, "").unwrap();
    assert!(!m.launch(op["id"].s()).unwrap());
    assert_eq!(m.reconcile(op["id"].s()), Err(Error("unknown")));
}
