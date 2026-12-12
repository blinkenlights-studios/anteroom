use super::*;

fn setup() -> (Scratch, Screens) {
    let dir = Scratch::new().unwrap();
    let path = dir.0.join("axi");
    fs::write(&path, include_bytes!("../../tests/fixtures/work-axi.cjs")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    // Run the production argument checks against a local command recorder.
    for (name, script) in [
        (
            "app-actions-guard.sh",
            include_str!("../../../../scripts/app-actions-guard.sh"),
        ),
        (
            "app-live-guard.sh",
            include_str!("../../../../scripts/app-live-guard.sh"),
        ),
    ] {
        let file = dir.0.join(name);
        let fake = script
            .lines()
            .map(|line| {
                if line.starts_with("axi=") {
                    "axi=$(dirname \"$0\")/axi"
                } else {
                    line
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!fake.contains("/Applications/"));
        fs::write(&file, fake).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fs::write(
        dir.0.join("work.json"),
        include_bytes!("../../tests/fixtures/work.json"),
    )
    .unwrap();
    let mut feed = crate::axi::Axi::new(&dir.0, dir.0.join("app-live-guard.sh")).unwrap();
    feed.action_path = dir.0.join("app-actions-guard.sh");
    let mut state = Screens::open(&dir.0, vec![Box::new(feed)]).unwrap();
    state
        .feeds
        .get_mut("infinitary")
        .unwrap()
        .poll(&mut state.core)
        .unwrap();
    state.ready = true;
    (dir, state)
}

#[test]
fn native_work() {
    let (_dir, mut s) = setup();
    let view = s.handle("read", &obj!("op"=>"work")).unwrap();
    assert_eq!(view["chiefCardId"].s(), "camp");
    assert_eq!(view["allowance"].list()[0]["left"].s(), "62%");
    let task = &view["projects"].list()[1]["tasks"].list()[0];
    assert_eq!(task["lines"].list().len(), 3);
    assert!(!view.to_string().contains("not-for-display"));
}

#[test]
fn messages_require_review_and_do_not_repeat() {
    let (dir, mut s) = setup();
    let body = obj!("version"=>1,"kind"=>"say","operationId"=>"msg-hike","reviewed"=>true,
            "text"=>"Where is the bridge?", "wait"=>true);
    let request = |b: &V| obj!("op"=>"message", "body"=>b.to_string());
    let send = request(&body);
    assert!(s.handle("read", &send).is_err());
    assert!(s.handle("decision", &send).is_err());
    s.messages = Some(crate::axi::Messages::new(dir.0.join("app-live-guard.sh")).unwrap());
    s.read_only = true;
    assert!(s.handle("decision", &send).is_err());
    s.read_only = false;
    for bad in [
        body.clone().without("reviewed"),
        body.clone().with("task", "BAD-1"),
        body.clone().with("text", "--file"),
        body.clone().with("text", "  "),
        body.clone().with("kind", "steer"),
    ] {
        assert!(s.handle("decision", &request(&bad)).is_err());
    }
    let first = s.handle("decision", &send).unwrap();
    assert_eq!(first["state"].s(), "waiting");
    assert!(
        s.handle(
            "decision",
            &request(&body.clone().with("text", "Other words"))
        )
        .is_err()
    );
    let status = obj!("op"=>"receipt","id"=>"msg-hike");
    for _ in 0..100 {
        if s.handle("read", &status).unwrap()["state"].s() != "waiting" {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    let receipt = s.handle("read", &status).unwrap();
    assert_eq!(receipt["level"].s(), "rung");
    assert!(receipt["reply"].s().contains("north trail"));
    assert_eq!(s.handle("decision", &send).unwrap(), receipt);
    assert_eq!(
        s.handle("read", &obj!("op"=>"messages"))
            .unwrap()
            .list()
            .len(),
        1
    );
    let log = fs::read_to_string(dir.0.join("calls")).unwrap();
    assert_eq!(log.matches("Where is the bridge?").count(), 1);
}
#[test]
fn guards_separate_reads_and_reviewed_commands() {
    let (dir, _) = setup();
    let calls = dir.0.join("calls");
    let before = fs::read(&calls).unwrap();
    for args in [
        vec!["allowance", "--json"],
        vec!["say", "hi", "--file", "notes", "--json"],
        vec!["say", "--help", "--json"],
        vec!["say", "hi", "--task", "--json", "--json"],
        vec!["say", "hi", "--wait", "--wait", "--json"],
        vec!["card", "act", "map", "share"],
        vec![
            "card",
            "act",
            "map",
            "share",
            "--version",
            "v",
            "--answer",
            "--file=x",
        ],
        vec![
            "card",
            "act",
            "map",
            "share",
            "--version",
            "v",
            "--answer",
            "name",
        ],
        vec!["card", "reply", "map", "hi", "--json", "--file"],
        vec!["card", "close", "map"],
        vec!["task", "steer", "RIDGE-14", "press"],
    ] {
        assert!(
            !Command::new(dir.0.join("app-actions-guard.sh"))
                .args(&args)
                .output()
                .unwrap()
                .status
                .success(),
            "{args:?}"
        );
    }
    assert!(
        !Command::new(dir.0.join("app-live-guard.sh"))
            .args(["say", "hello", "--json"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read(&calls).unwrap(), before);
    let args = [
        "card",
        "act",
        "map",
        "share",
        "--version",
        "edition/1",
        "--answer",
        "tags=blue",
        "--answer",
        "note=a b; $(ignored)",
    ];
    assert!(
        Command::new(dir.0.join("app-actions-guard.sh"))
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(
        parse(fs::read_to_string(calls).unwrap().lines().last().unwrap()).unwrap(),
        V::Array(args.into_iter().map(V::from).collect())
    );
}

#[test]
fn card_reply_rechecks_the_offer_before_launch() {
    let (dir, mut s) = setup();
    s.messages = Some(crate::axi::Messages::new(dir.0.join("app-live-guard.sh")).unwrap());
    let rows = s.handle("read", &obj!("op"=>"snapshot")).unwrap();
    let row = rows["items"]
        .list()
        .iter()
        .find(|item| item["key"]["object"].s() == "map")
        .unwrap();
    let body = obj!("version"=>1,"reviewed"=>true,"kind"=>"cardReply","operationId"=>"msg-map","text"=>"Include the key",
        "card"=>obj!("key"=>&row["key"],"revision"=>&row["revision"]));
    let file = dir.0.join("work.json");
    let original = fs::read_to_string(&file).unwrap();
    fs::write(&file, original.replace("edition/1", "edition/3")).unwrap();
    let send = obj!("op"=>"message","body"=>body.to_string());
    assert_eq!(s.handle("decision", &send), Err(Error("superseded")));
    assert!(
        !fs::read_to_string(dir.0.join("calls"))
            .unwrap()
            .contains("Include the key")
    );
    fs::write(file, original).unwrap();
    assert_eq!(s.handle("decision", &send).unwrap()["state"].s(), "waiting");
    let status = obj!("op"=>"receipt","id"=>"msg-map");
    for _ in 0..100 {
        if s.handle("read", &status).unwrap()["state"].s() != "waiting" {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(s.handle("read", &status).unwrap()["level"].s(), "rung");
}
