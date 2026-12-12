use crate::{intake::valid_id, store::AskStore, *};
use std::{
    collections::HashSet,
    io::Read,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub fn capability(manifest: &V, name: &str) -> Result<()> {
    check("adapter", manifest)?;
    require(
        name != "control"
            && manifest["capabilities"]
                .list()
                .iter()
                .any(|v| v.s() == name),
        "refused",
    )?;
    if name == "sends" {
        require(
            manifest["runMode"].s() != "read-only" && !manifest["sendRoutes"].list().is_empty(),
            "refused",
        )?;
    }
    Ok(())
}

/// Both arguments are fixed by the owning adapter. No request supplies argv.
pub fn command_read(exe: &Path, args: &[&str], limit: usize, deadline: Duration) -> Result<V> {
    let data = command_bytes(exe, args, limit, deadline)?;
    parse(std::str::from_utf8(&data).map_err(|_| Error("stale"))?)
}
pub fn command_bytes(
    exe: &Path,
    args: &[&str],
    limit: usize,
    deadline: Duration,
) -> Result<Vec<u8>> {
    require(exe.is_absolute(), "refused")?;
    let mut child = Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let stdout = child.stdout.take().unwrap();
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut stream = stdout.take(limit as u64 + 1);
        stream.read_to_end(&mut bytes)?;
        std::io::copy(&mut stream.into_inner(), &mut std::io::sink())?;
        Ok::<_, Error>(bytes)
    });
    let start = Instant::now();
    loop {
        if start.elapsed() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error("stale"));
        }
        if reader.is_finished()
            && let Some(status) = child.try_wait()?
        {
            require(status.success(), "stale")?;
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    let data = reader.join().map_err(|_| Error("stale"))??;
    require(data.len() <= limit, "stale")?;
    Ok(data)
}

pub fn render(card: &V) -> V {
    let available = match card["kind"].s() {
        "decision" | "question" => card["lookup"].yes(),
        "approval" => card["ask"]["kind"].s() == "permission" && card["subscribed"].yes(),
        _ => false,
    };
    let enabled = available && card["checked"].yes() && card["complete"].yes();
    let mut result = obj!("text"=>&card["ask"]["title"],"openInSource"=>!enabled,
        "actions"=>if enabled{card["ask"]["options"].clone()}else{V::Array(vec![])});
    for field in ["questions", "recommended", "sourceVersion"] {
        if card.has(field) {
            result = result.with(field, &card[field]);
        }
    }
    result
}

fn content(card: &V) -> &V {
    if card.has("note") {
        &card["note"]
    } else {
        &card["ask"]
    }
}
impl Core {
    pub fn start_reader(&self, source: &str, cursor: i64) -> Result<()> {
        self.adapter(source, "signals")?;
        require(
            cursor >= 0 && self.db.get(&format!("source/{source}"))? != V::Null,
            "refused",
        )?;
        let k = format!("reader/{source}");
        require(self.db.get(&k)? == V::Null, "refused")?;
        self.reader_lost(source)?;
        self.db
            .put(&k, &obj!("cursor"=>cursor,"cards"=>Vec::<V>::new()))
    }
    pub fn refresh(&mut self, source: &str, snapshot: &V) -> Result<()> {
        let result = self.commit_read(source, snapshot);
        if result.is_err() {
            self.reader_lost(source)?;
        }
        result
    }
    fn commit_read(&self, source: &str, s: &V) -> Result<()> {
        self.adapter(source, "signals")?;
        let name = format!("reader/{source}");
        let old = self.db.get(&name)?;
        require(
            old != V::Null
                && s["version"].n() == 1
                && s["complete"].yes()
                && s["cursor"].n() >= old["cursor"].n()
                && matches!(s["cards"], V::Array(_)),
            "stale",
        )?;
        let origin = self.db.get(&format!("source/{source}"))?;
        require(origin["owner"].s() == self.owner, "refused")?;
        let mut seen = HashSet::new();
        let mut offers = HashSet::new();
        let tx = self.db.begin()?;
        let mut seq = self.log()?.len() as i64;
        for card in s["cards"].list() {
            let a = content(card);
            if card.has("note") {
                require(
                    card["kind"].s() == "note"
                        && !card.has("ask")
                        && valid_id(card["occurrence"].s())
                        && valid_id(a["sessionId"].s())
                        && a["revision"].n() >= 0
                        && !a["title"].s().is_empty()
                        && matches!(a["detail"], V::Text(_))
                        && seen.insert((a["sessionId"].s(), card["occurrence"].s())),
                    "refused",
                )?;
                continue;
            }
            check("ask", a)?;
            require(
                a["source"].s() == source
                    && a["owner"].s() == self.owner
                    && (a["kind"].s() == "question"
                        || (a["kind"].s() == "permission" && card["kind"].s() == "approval"))
                    && valid_id(a["sessionId"].s())
                    && valid_id(card["occurrence"].s())
                    && valid_id(a["id"].s())
                    && seen.insert((a["sessionId"].s(), card["occurrence"].s()))
                    && offers.insert(a["id"].s()),
                "refused",
            )?;
        }
        // Validate the entire list before mutating the source's projection.
        for (opening, cards) in [(false, &old["cards"]), (true, &s["cards"])] {
            for card in cards.list() {
                let a = content(card);
                let opposite = if opening { &old["cards"] } else { &s["cards"] };
                if let Some(other) = opposite.list().iter().find(|c| {
                    c["occurrence"] == card["occurrence"]
                        && content(c)["sessionId"] == a["sessionId"]
                }) {
                    require(other == card, "superseded")?;
                    continue;
                }
                seq += 1;
                let id = format!("reader/{seq}");
                let (kind, payload) = if opening && card.has("note") {
                    self.db.put(&format!("note/{id}"), a)?;
                    ("status", obj!("state"=>"note","lastMessage"=>&a["title"]))
                } else if opening {
                    self.db.open_ask(a)?;
                    self.db
                        .put(&format!("binding/{id}"), &obj!("ask"=>a,"held"=>false))?;
                    self.db.put(&format!("card/{}", a["id"].s()), card)?;
                    if a["kind"].s() == "permission" {
                        ("approval", obj!("command"=>&a["detail"]))
                    } else {
                        (
                            "question",
                            obj!("question"=>&a["title"],"options"=>&a["options"]),
                        )
                    }
                } else {
                    ("status", obj!("state"=>"closed"))
                };
                let event = obj!("version"=>1,"kind"=>kind,"id"=>id,"source"=>source,"account"=>&origin["endpoint"]["accountId"],
                    "object"=>&a["sessionId"],"occurrence"=>&card["occurrence"],"revision"=>&a["revision"],"owner"=>&*self.owner,"ownerSequence"=>seq,"payload"=>payload);
                check("event", &event)?;
                self.db.insert(&event)?;
            }
        }
        self.db.put(&name, s)?;
        self.db.put(&format!("offline/{source}"), &false.into())?;
        tx.commit()?;
        Ok(())
    }
}

impl Core {
    pub fn register_adapter(&self, peer: crate::policy::Peer, manifest: &V) -> Result<()> {
        require(peer == crate::policy::Peer::Admin, "refused")?;
        check("adapter", manifest)?;
        let source = manifest["source"].s();
        let origin = self.db.get(&format!("source/{source}"))?;
        require(origin["runMode"] == manifest["runMode"], "refused")?;
        self.db.put(&format!("adapter/{source}"), manifest)
    }
    pub fn adapter(&self, source: &str, name: &str) -> Result<V> {
        let manifest = self.db.get(&format!("adapter/{source}"))?;
        capability(&manifest, name)?;
        Ok(manifest)
    }
}
