//! Reviewed native messages. A slow first mate must not hold the screen lock.
use super::*;
use crate::screens::SCREEN;

pub(crate) struct Messages {
    reader: PathBuf,
    pub guard: PathBuf,
    active: Option<(String, thread::JoinHandle<Result<V>>)>,
}

impl Messages {
    pub fn new(reader: PathBuf) -> Result<Self> {
        let guard = reader.with_file_name("app-actions-guard.sh");
        require(
            guard.is_file(),
            "missing app-actions-guard.sh beside read executable",
        )?;
        Ok(Self {
            reader,
            guard,
            active: None,
        })
    }

    pub fn collect(&mut self, c: &Core) -> Result<()> {
        if self
            .active
            .as_ref()
            .is_some_and(|(_, worker)| worker.is_finished())
        {
            let (id, worker) = self.active.take().unwrap();
            let result = worker
                .join()
                .ok()
                .and_then(Result::ok)
                .unwrap_or_else(|| obj!("state"=>"unknown"));
            c.db.put(&format!("message-result/{id}"), &result)?;
        }
        Ok(())
    }

    pub fn send(&mut self, c: &Core, raw: &str, m: &V, now: &str) -> Result<V> {
        let id = m["operationId"].s();
        let text = m["text"].s();
        let reply = m["kind"].s() == "cardReply";
        require(
            matches!(m,V::Object(fields) if fields.keys().all(|k| matches!(k.as_str(),
            "version"|"operationId"|"reviewed"|"kind"|"text"|"card"|"task"|"wait")))
                && id.starts_with("msg-")
                && (5..=96).contains(&id.len())
                && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && m["version"].n() == 1
                && m["reviewed"].yes()
                && (reply || m["kind"].s() == "say")
                && (!m.has("wait") || matches!(m["wait"], V::Bool(_)))
                && (!reply || m.has("card") && !m.has("task") && !m.has("wait"))
                && text.trim() == text
                && valid_id(text)
                && text.chars().count() <= 2048,
            "refused",
        )?;
        c.authorize(Peer::Screen(SCREEN), "reply", NAME, now)?;
        let key = format!("message/{id}");
        let old = c.db.get(&key)?;
        if old != V::Null {
            require(old["raw"].s() == raw, "refused")?;
            return receipt(c, id, Some(self));
        }
        require(self.active.is_none(), "busy")?;
        c.health(NAME)?;
        c.adapter(NAME, "sends")?;
        if m.has("task") {
            let work = work::screen(c)?;
            require(
                valid_id(m["task"].s())
                    && work["freshness"].s() == "fresh"
                    && work["projects"]
                        .list()
                        .iter()
                        .flat_map(|p| p["tasks"].list())
                        .any(|t| t["key"] == m["task"] && t["freshness"].s() == "fresh"),
                "stale",
            )?;
        }
        if m.has("card") {
            let target = &m["card"];
            let key = &target["key"];
            require(key["source"].s() == NAME, "refused")?;
            let detail = c.detail(key, target["revision"].n(), now)?;
            if detail.has("ask") {
                require(
                    c.db.winner(detail["ask"]["id"].s())? == V::Null,
                    "already answered",
                )?;
            }
            let current = Axi::show_card(&self.reader, key["object"].s())?;
            require(
                open(&current) && map_card(&current)?["occurrence"] == key["occurrence"],
                "superseded",
            )?;
        }
        // Persist before spawning. A crash can leave an unknown outcome, never a retry.
        c.db.put(&key, &obj!("at"=>now,"raw"=>raw))?;
        let mut recent = c.db.get("message-ids")?.list().to_vec();
        recent.push(id.into());
        if recent.len() > 20 {
            recent.remove(0);
        }
        c.db.put("message-ids", &recent.into())?;
        let guard = self.guard.clone();
        let request = m.clone();
        self.active = Some((id.into(), thread::spawn(move || deliver(&guard, &request))));
        Ok(obj!("state"=>"waiting"))
    }
}

fn deliver(guard: &Path, m: &V) -> Result<V> {
    let card = m["card"]["key"]["object"].s();
    let text = m["text"].s();
    let mut receipt = proof("rung", "provider accepted message");
    if m["kind"].s() == "cardReply" {
        let ack = command_read(
            guard,
            &["card", "reply", card, text, "--json"],
            LIMIT,
            DEADLINE,
        )?;
        require(
            ack["card"].s() == card && ack["replied"].s() == "yes",
            "unknown",
        )?;
    } else {
        let mut args = vec!["say", text];
        if m.has("card") {
            args.extend(["--card", card]);
        }
        if m.has("task") {
            args.extend(["--task", m["task"].s()]);
        }
        let wait = m["wait"].yes();
        if wait {
            args.push("--wait");
        }
        args.push("--json");
        let ack = command_read(
            guard,
            &args,
            LIMIT,
            if wait {
                Duration::from_secs(55)
            } else {
                DEADLINE
            },
        )?;
        require(
            ack["sent"].s() == "yes" && (wait || ack["to"].s() == "your first mate"),
            "unknown",
        )?;
        let reply = ack["reply"].s().trim();
        if wait
            && !ack["problem"].yes()
            && !reply.is_empty()
            && !reply.starts_with("none yet after ")
        {
            receipt = receipt.with("reply", reply.chars().take(4096).collect::<String>());
        }
    }
    Ok(receipt)
}

pub fn receipt(c: &Core, id: &str, messages: Option<&Messages>) -> Result<V> {
    require(c.db.get(&format!("message/{id}"))? != V::Null, "refused")?;
    if messages
        .and_then(|m| m.active.as_ref())
        .is_some_and(|(active, _)| active == id)
    {
        return Ok(obj!("state"=>"waiting"));
    }
    let result = c.db.get(&format!("message-result/{id}"))?;
    Ok(if result == V::Null {
        obj!("state"=>"unknown")
    } else {
        result
    })
}

pub fn history(c: &Core, messages: Option<&Messages>) -> Result<V> {
    let mut rows = Vec::new();
    for id in c.db.get("message-ids")?.list() {
        let record = c.db.get(&format!("message/{}", id.s()))?;
        let m = parse(record["raw"].s())?;
        rows.push(obj!("id"=>id,"at"=>&record["at"],"kind"=>&m["kind"],"text"=>&m["text"],
            "task"=>&m["task"],"card"=>&m["card"]["key"]["object"],"receipt"=>receipt(c,id.s(),messages)?));
    }
    Ok(rows.into())
}
