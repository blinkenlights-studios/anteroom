use super::*;

pub fn start(exe: &Path, dir: &Path, owner: &str) -> Result<Client> {
    let c = Client::start(exe, dir, owner)?;
    c.call("admin", &obj!("op"=>"configure"))?;
    Ok(c)
}
pub fn hold(c: &Client) -> Result<()> {
    let command = "Format the sample document";
    let event = example("event")?
        .with("kind", "approval")
        .with("payload", obj!("command"=>command));
    let ask = example("ask")?
        .with("kind", "permission")
        .with("title", "Allow this action once?")
        .with(
            "options",
            vec![
                obj!("id"=>"allow","label"=>"Allow once"),
                obj!("id"=>"deny","label"=>"Deny"),
            ],
        )
        .with("detail", command);
    c.call("intake", &obj!("op"=>"hold","event"=>event,"ask"=>ask))?;
    Ok(())
}
fn approval() -> Result<V> {
    Ok(example("decision-envelope")?.with("decision", obj!("scope"=>"one-shot","choice"=>"allow")))
}
pub fn settle(c: &Client) -> Result<()> {
    let event = example("event")?
        .with("id", "settled")
        .with("kind", "answered")
        .with("payload", obj!());
    c.call("intake", &obj!("op"=>"settle","event"=>event))?;
    Ok(())
}
pub fn decide(c: &Client, role: &str, device: &str, raw: &str) -> Result<V> {
    c.call(
        role,
        &obj!("op"=>"decide","transport"=>transport(device,"decide",obj!("body"=>raw))),
    )
}
fn sync(a: &Client, b: &Client, cursor: i64) -> Result<V> {
    let t = transport("peer", "read", obj!("cursor"=>cursor));
    let batch = a.call("replica", &obj!("op"=>"pull","transport"=>t))?;
    b.call(
        "replica",
        &obj!("op"=>"apply","batch"=>batch,"full"=>cursor==0),
    )?;
    b.call("read", &obj!("op"=>"union"))
}
pub fn pair(exe: &Path) -> Result<V> {
    let scratch = Scratch::new()?;
    let a = start(exe, &scratch.0.join("a"), "core-1")?;
    let b = start(exe, &scratch.0.join("b"), "core-2")?;
    hold(&a)?;
    let local = a.call("read", &obj!("op"=>"snapshot"))?;
    let copy = sync(&a, &b, 0)?;
    require(
        local["items"] == copy["items"] && copy["items"].list().len() == 1,
        "row mismatch",
    )?;
    let row = &copy["items"].list()[0];
    let location = b.call(
        "read",
        &obj!("op"=>"locate","key"=>&row["key"],"revision"=>&row["revision"]),
    )?;
    require(
        location["owner"].s() == "core-1" && location["askId"] == row["askId"],
        "owner mismatch",
    )?;
    let detail = a.call(
        "read",
        &obj!("op"=>"detail","key"=>&row["key"],"revision"=>&row["revision"]),
    )?;
    require(
        detail["owner"].s() == "core-1"
            && detail["ask"]["id"] == row["askId"]
            && !detail["ask"]["detail"].s().is_empty(),
        "detail mismatch",
    )?;
    let d = approval()?;
    require(
        decide(&a, "intake", "device-1", &d.to_string()) == Err(Error("refused")),
        "intake crossed boundary",
    )?;
    require(
        decide(&b, "decision", "device-1", &d.to_string()).is_err(),
        "replica accepted decision",
    )?;
    let result = decide(&a, "decision", "device-1", &d.to_string())?;
    require(result["level"].s() == "rung", "incorrect delivery")?;
    let hook = a.hook()?;
    require(
        hook["operationId"] == d["operationId"]
            && hook["answer"] == obj!("choice"=>&d["decision"]["choice"]),
        "wrong hook",
    )?;
    let loser = d
        .clone()
        .with("operationId", "operation-2")
        .with("caller", obj!("kind"=>"screen","deviceId"=>"device-2"))
        .with("decision", d["decision"].clone().with("choice", "deny"));
    require(
        decide(&a, "other-screen", "device-2", &loser.to_string())
            == Err(Error("already answered")),
        "second choice won",
    )?;
    let proof = a.call("intake", &obj!("op"=>"pickup","id"=>&d["operationId"]))?;
    require(proof["level"].s() == "picked up", "pickup missing")?;
    settle(&a)?;
    let end = sync(&a, &b, copy["cursor"]["core-1"].n())?;
    let owner = a.call("read", &obj!("op"=>"snapshot"))?;
    let calls = a.call("admin", &obj!("op"=>"calls"))?;
    require(
        calls.n() == 1
            && end["items"].list().is_empty()
            && owner["items"] == end["items"]
            && owner["cursor"]["core-1"] == end["cursor"]["core-1"],
        "diverged",
    )?;
    Ok(
        obj!("ask"=>&row["askId"],"cursor"=>&end["cursor"],"calls"=>calls,"level"=>&proof["level"],"loser"=>"already answered"),
    )
}

pub fn offline(exe: &Path) -> Result<V> {
    use anteroom_core::sync::Companion;
    let mut results = V::object();
    for expected in ["already answered", "expired", "refused", "receipt"] {
        let scratch = Scratch::new()?;
        let a = start(exe, &scratch.0.join("owner"), "core-1")?;
        hold(&a)?;
        let path = scratch.0.join("phone");
        let companion = Companion::open(&path)?;
        companion.cache("core-1", &a.call("read", &obj!("op"=>"snapshot"))?)?;
        let raw = approval()?.to_string();
        companion.queue("core-1", &raw)?;
        let queued = companion.flush("operation-1", "core-1", NOW, |_| {
            Err(Error("owner offline"))
        })?;
        require(queued["state"].s() == "queued offline", "false delivery")?;
        drop(companion);
        let now = match expected {
            "already answered" => {
                settle(&a)?;
                NOW
            }
            "expired" => "2031-01-01T00:00:00Z",
            "refused" => {
                a.call("admin", &obj!("op"=>"revoke","id"=>"device-1"))?;
                NOW
            }
            _ => NOW,
        };
        let companion = Companion::open(&path)?;
        let result = companion.flush("operation-1", "core-1", now, |body| {
            decide(&a, "decision", "device-1", body)
        })?;
        require(result["state"].s() == expected, "unexpected outbox outcome")?;
        let repeat = companion.flush("operation-1", "core-1", now, |_| {
            Err(Error("unexpected send"))
        })?;
        require(result == repeat, "outbox replayed")?;
        if expected == "receipt" {
            require(
                a.hook()?["operationId"].s() == "operation-1",
                "missing hook",
            )?;
        }
        let calls = a.call("admin", &obj!("op"=>"calls"))?;
        require(
            calls.n() == i64::from(expected == "receipt"),
            "wrong call count",
        )?;
        results = results.with(expected, calls);
    }
    Ok(obj!("state"=>"queued offline","calls"=>results))
}

fn card(c: &Client, ask: &V, occurrence: &str) -> Result<()> {
    let item = obj!("ask"=>ask,"kind"=>"decision","occurrence"=>occurrence,"checked"=>true,"lookup"=>true,"complete"=>true);
    c.call("intake", &obj!("op"=>"card","cursor"=>1,"card"=>item))?;
    Ok(())
}

pub fn recover(exe: &Path) -> Result<V> {
    let scratch = Scratch::new()?;
    let path = scratch.0.join("card-owner");
    let mut a = start(exe, &path, "core-1")?;
    card(&a, &example("ask")?, "ask-1")?;
    let raw = example("decision-envelope")?.to_string();
    a.call("admin", &obj!("op"=>"crash-next"))?;
    require(
        decide(&a, "decision", "device-1", &raw).is_err() && a.crashed()?,
        "missing interruption",
    )?;
    drop(a);
    let reopened = Client::start(exe, &path, "core-1")?;
    let request = obj!("op"=>"receipt","id"=>"operation-1");
    require(
        reopened.call("read", &request) == Err(Error("unknown")),
        "false receipt",
    )?;
    let count = obj!("op"=>"calls");
    require(reopened.call("admin", &count)?.n() == 1, "missing send")?;
    let receipt = reopened.call("read", &request.with("op", "reconcile"))?;
    require(
        receipt["level"].s() == "picked up"
            && decide(&reopened, "decision", "device-1", &raw)? == receipt,
        "missing proof",
    )?;
    require(reopened.call("admin", &count)?.n() == 1, "duplicate send")?;

    let path = scratch.0.join("hook-owner");
    let mut live = start(exe, &path, "core-1")?;
    hold(&live)?;
    live.stop()?;
    // The fixture bridge returns to its own prompt when the held socket closes.
    require(live.hook().is_err(), "unexpected approval")?;
    let restart = Client::start(exe, &path, "core-1")?;
    let snapshot = restart.call("read", &obj!("op"=>"snapshot"))?;
    require(
        snapshot["items"]
            .list()
            .first()
            .is_some_and(|row| row["freshness"].s() == "stale")
            && restart.call("admin", &count)?.n() == 0,
        "dead hold was revived",
    )?;
    Ok(
        obj!("beforeLookup"=>"unknown","afterLookup"=>&receipt["level"],"calls"=>1,"hold"=>"prompt fallback"),
    )
}

pub fn brief(exe: &Path) -> Result<V> {
    let scratch = Scratch::new()?;
    let dir = scratch.0.join("owner");
    let a = start(exe, &dir, "core-1")?;
    hold(&a)?;
    settle(&a)?;
    let ask = example("ask")?.with("id", "ask-2");
    card(&a, &ask, "second")?;
    let event = example("event")?
        .with("id", "stuck-1")
        .with("kind", "status")
        .with("occurrence", "third")
        .with("payload", obj!("state"=>"stuck"));
    a.call("intake", &obj!("op"=>"status","event"=>event))?;
    let read = |c: &Client| -> Result<(V, V)> {
        Ok((
            c.call("read", &obj!("op"=>"snapshot"))?,
            c.call("read", &obj!("op"=>"brief"))?,
        ))
    };
    let first = read(&a)?;
    drop(a);
    for _ in 0..2 {
        let reopened = Client::start(exe, &dir, "core-1")?;
        require(read(&reopened)? == first, "replay mismatch")?;
    }
    let mut evidence = V::object();
    for group in ["finished", "waiting", "stuck"] {
        let entries = first.1[group].list();
        require(
            entries.len() == 1 && !entries[0]["evidence"].s().is_empty(),
            "brief evidence missing",
        )?;
        evidence = evidence.with(group, &entries[0]["evidence"]);
    }
    Ok(obj!("cursor"=>&first.0["cursor"],"evidence"=>evidence,"replays"=>2))
}
