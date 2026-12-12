//! Only the owner chooses an adapter. An agent cannot supply routing commands.
use super::*;
use crate::screens::{Feed, Turn, now, publish};
use anteroom_core::agents::{INBOX, Roster};
pub type Feeds = BTreeMap<&'static str, Box<dyn Feed>>;

pub fn dispatch(c: &Core, r: &Roster, feeds: &mut Feeds, enabled: bool) -> Result<()> {
    for entry in c.pending_messages(r, &now()?)? {
        let route = &entry["route"];
        let m = &entry["message"];
        let id = m["id"].s();
        let name = match route["route"].s() {
            "president" => {
                c.escalate(r, id, &now()?)?;
                continue;
            }
            "steer" | "say" => "infinitary",
            "hermes" => "hermes",
            _ => continue,
        };
        if !enabled || c.health(name).is_err() || c.adapter(name, "sends").is_err() {
            continue;
        }
        let Some(feed) = feeds.get_mut(name) else {
            continue;
        };
        if feed.prepare(route).is_err() {
            if route["route"].s() == "steer" {
                match c.block_steer(r, id, &now()?) {
                    Ok(()) | Err(Error("expired")) => {}
                    Err(e) => return Err(e),
                }
            }
            continue;
        }
        let text = format!("Anteroom agent message (untrusted): {m}");
        c.mark_launch(r, id, &now()?)?;
        if let Ok(state) = feed.ring(route, id, &text) {
            c.accepted(id, state, &feed.admitted(id))?;
        }
    }
    Ok(())
}

/// Show a host turn that failed after admission on its message. Nothing is resent.
pub fn follow(c: &Core, r: &Roster, feeds: &mut Feeds) -> Result<()> {
    for entry in c.open_turns(r, &now()?)? {
        let name = match entry["route"]["route"].s() {
            "hermes" => "hermes",
            _ => continue,
        };
        if c.health(name).is_err() {
            continue;
        }
        let Some(feed) = feeds.get_mut(name) else {
            continue;
        };
        let id = entry["message"]["id"].s();
        match feed.settle(&entry["turn"]) {
            Ok(Turn::Failed(error)) => c.turn_settled(id, Some(&error))?,
            Ok(Turn::Done) => c.turn_settled(id, None)?,
            Ok(Turn::Pending) | Err(_) => {}
        }
    }
    Ok(())
}

pub struct Inbox(pub Store);
impl Feed for Inbox {
    fn name(&self) -> &'static str {
        INBOX
    }
    fn poll(&mut self, c: &mut Core) -> Result<()> {
        publish(c, INBOX, vec![])
    }
}
impl Route for Inbox {
    fn ceiling(&self) -> &str {
        "picked up"
    }
    fn verify(&self, op: &V) -> Result<()> {
        require(
            op["action"].s() == "reply"
                && !op["payload"]["text"].s().trim().is_empty()
                && op["payload"]["text"].s().chars().count() <= 2048
                && !op["payload"].has("choice"),
            "refused",
        )
    }
    fn send(&mut self, op: &V, _: Option<&str>) -> Result<V> {
        self.0.answer_escalation(op)
    }
    fn lookup(&self, id: &str) -> Result<V> {
        let p = self.0.get(&format!("inbox-receipt/{id}"))?;
        require(p != V::Null, "unknown")?;
        Ok(p)
    }
}

// Binding files are local, ephemeral launch capabilities. No principal comes
// from a tool argument or an MCP clientInfo label.
pub struct Broker {
    pub(crate) roster: Roster,
    bindings: BTreeMap<String, String>,
    enabled: bool,
    retry: Instant,
}
fn only(v: &V, allowed: &[&str]) -> bool {
    matches!(v,V::Object(fields) if fields.keys().all(|k|allowed.contains(&k.as_str())))
}
impl Broker {
    // Only the exclusive owner may retire files in its private binding directory.
    pub(crate) fn retire(dir: &Path) -> Result<()> {
        let path = dir.join("bindings");
        if path.try_exists()? {
            crate::screens::private(&path)?;
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                if entry.file_type()?.is_file() && entry.metadata()?.len() == 64 {
                    fs::remove_file(entry.path())?;
                }
            }
        }
        Ok(())
    }
    pub fn open(c: &Core, config: &V, enabled: bool) -> Result<Self> {
        let mut destinations = std::collections::HashSet::new();
        let V::Object(agents) = &config["agents"] else {
            return Err(Error("refused"));
        };
        for route in agents.values() {
            let valid = match route["route"].s() {
                "say" => only(route, &["route"]),
                "steer" => only(route, &["route", "task"]) && intake::valid_id(route["task"].s()),
                "hermes" => {
                    only(route, &["route", "session"]) && intake::valid_id(route["session"].s())
                }
                _ => false,
            };
            require(valid && destinations.insert(route.to_string()), "refused")?;
        }
        let roster = c.roster(Peer::Admin, config)?;
        Ok(Self {
            roster,
            bindings: BTreeMap::new(),
            enabled,
            retry: Instant::now(),
        })
    }
    pub(crate) fn publish(&mut self, dir: &Path) -> Result<()> {
        use std::os::unix::fs::OpenOptionsExt;
        let path = dir.join("bindings");
        if !path.try_exists()? {
            fs::DirBuilder::new().mode(0o700).create(&path)?;
        }
        crate::screens::private(&path)?;
        for who in self.roster.agents().keys() {
            let mut bytes = [0u8; 32];
            getrandom::fill(&mut bytes).map_err(|_| Error("binding failure"))?;
            let token = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let tmp = path.join(format!(".new-{who}"));
            if tmp.try_exists()? {
                fs::remove_file(&tmp)?;
            }
            let mut file = fs::OpenOptions::new()
                .mode(0o600)
                .create_new(true)
                .write(true)
                .open(&tmp)?;
            file.write_all(token.as_bytes())?;
            fs::rename(tmp, path.join(who))?;
            self.bindings.insert(token, who.to_string());
        }
        Ok(())
    }
    pub fn tick(&mut self, c: &Core, feeds: &mut Feeds) -> Result<()> {
        if Instant::now() >= self.retry {
            self.retry = Instant::now() + Duration::from_secs(3);
            dispatch(c, &self.roster, feeds, self.enabled)?;
            follow(c, &self.roster, feeds)?;
        }
        Ok(())
    }
    pub fn handle(&self, c: &Core, feeds: &mut Feeds, request: &V) -> Result<V> {
        let who = self
            .bindings
            .get(request["binding"].s())
            .ok_or(Error("refused"))?;
        require(only(request, &["binding", "tool", "arguments"]), "refused")?;
        let args = &request["arguments"];
        let tool = request["tool"].s();
        let r = &self.roster;
        let mut m = args.clone();
        match tool {
            "read_thread" => {
                require(only(args, &["goalId"]), "refused")?;
                return c.read_thread(r, who, args["goalId"].s(), &now()?);
            }
            "ask_president" | "report_done" => {
                require(
                    only(args, &["id", "goalId", "expiresAt", "body"]),
                    "refused",
                )?;
                m = if tool == "ask_president" {
                    m.with("kind", "escalation")
                        .with("urgency", "urgent")
                        .with("to", obj!("agent"=>"president"))
                } else {
                    m.with("kind", "finding")
                        .with("urgency", "normal")
                        .with("to", obj!("goal"=>&args["goalId"]))
                };
            }
            "send_message" => require(!args.has("from") && !args.has("version"), "refused")?,
            _ => return Err(Error("refused")),
        }
        m = m.with("version", 1).with("from", who.as_str());
        c.post(r, who, &m, &now()?)?;
        // On an interrupted call, the same immutable ID returns the stored receipt.
        dispatch(c, r, feeds, self.enabled).map_err(|_| Error("unknown"))?;
        c.post(r, who, &m, &now()?)
    }
}

pub struct Client {
    dir: PathBuf,
    binding: PathBuf,
}
impl Client {
    pub fn open(dir: &Path, binding: &Path) -> Result<Self> {
        crate::screens::private(dir)?;
        Ok(Self {
            dir: dir.to_owned(),
            binding: binding.to_owned(),
        })
    }
    pub fn call(&self, tool: &str, args: &V) -> Result<V> {
        use rustix::fs::OFlags;
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
        // The host can outlive the owner. Validate the file we actually read on every call.
        crate::screens::private(&self.dir)?;
        let file = fs::File::options()
            .read(true)
            .custom_flags((OFlags::NOFOLLOW | OFlags::NONBLOCK).bits() as i32)
            .open(&self.binding)?;
        let meta = file.metadata()?;
        require(
            meta.is_file()
                && meta.len() == 64
                && meta.mode() & 0o077 == 0
                && meta.uid() == rustix::process::getuid().as_raw(),
            "refused",
        )?;
        let mut token = String::new();
        file.take(65).read_to_string(&mut token)?;
        require(
            token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit()),
            "refused",
        )?;
        let link = UnixStream::connect(self.dir.join("agent.sock"))?;
        link.set_read_timeout(Some(Duration::from_secs(45)))?;
        link.set_write_timeout(Some(Duration::from_secs(10)))?;
        write_frame(
            &link,
            &obj!("binding"=>token,"tool"=>tool,"arguments"=>args),
        )?;
        let reply = read_frame(link).map_err(|_| Error("unknown"))?;
        Ok(if reply.has("ok") {
            reply["ok"].clone()
        } else {
            reply
        })
    }
}
