use crate::{
    store::{AskStore, FileMailbox, Journal, Store},
    *,
};
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
};

pub fn key(e: &V) -> V {
    obj!("source"=>&e["source"],"account"=>&e["account"],"object"=>&e["object"],"occurrence"=>&e["occurrence"])
}
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && !id.starts_with('-') && !id.contains('\0')
}

pub struct Core {
    writer: std::fs::File,
    pub db: Store,
    pub mailbox: FileMailbox,
    pub owner: String,
    // Only a live bridge owns a wait. Never restore socket identity from disk.
    pub(crate) holds: HashMap<String, String>,
}
impl Drop for Core {
    fn drop(&mut self) {
        // A concurrently spawning adapter can retain a copy until exec.
        // Release our lock explicitly before a replacement owner starts.
        let _ = self.writer.unlock();
    }
}
impl Core {
    pub fn open(dir: &Path, owner: &str) -> Result<Self> {
        require(valid_id(owner), "refused")?;
        std::fs::create_dir_all(dir)?;
        let writer = std::fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("writer.lock"))?;
        writer.try_lock().map_err(|_| Error("contested"))?;
        let db = Store::open(dir)?;
        let prior = db.get("owner")?;
        if prior == V::Null {
            db.put("owner", &owner.into())?;
        } else {
            require(prior.s() == owner, "refused")?;
        }
        // An old cursor is not evidence that a command reader is still alive.
        for source in db.readers()? {
            db.put(&format!("offline/{source}"), &true.into())?;
        }
        Ok(Self {
            writer,
            db,
            owner: owner.into(),
            holds: HashMap::new(),
            mailbox: FileMailbox::open(dir)?,
        })
    }
    pub fn enroll(&self, id: &str, source: &V) -> Result<()> {
        check("source", source)?;
        require(valid_id(id), "refused")?;
        let k = format!("source/{id}");
        let prior = self.db.get(&k)?;
        if (prior != V::Null && prior["owner"] != source["owner"])
            || self.db.get(&format!("remote/{id}"))? != V::Null
        {
            self.db.put(&format!("contested/{id}"), &true.into())?;
            return Err(Error("contested"));
        }
        require(
            source["owner"].s() == self.owner && (prior == V::Null || &prior == source),
            "refused",
        )?;
        self.db.put(&k, source)
    }
    pub fn health(&self, id: &str) -> Result<()> {
        require(!self.db.get(&format!("contested/{id}"))?.yes(), "contested")?;
        require(
            self.db.get(&format!("source/{id}"))?["owner"].s() == self.owner,
            "refused",
        )?;
        require(
            !self.db.stale(&self.owner)? && !self.db.get(&format!("offline/{id}"))?.yes(),
            "stale",
        )
    }
    pub fn reader_lost(&self, id: &str) -> Result<()> {
        self.db.put(&format!("offline/{id}"), &true.into())
    }
    pub fn log(&self) -> Result<Vec<V>> {
        self.db.events(&self.owner)
    }
    pub fn ingest(
        &mut self,
        source: &str,
        event: &V,
        ask: Option<&V>,
        link: Option<&str>,
        overloaded: bool,
    ) -> Result<()> {
        self.health(source)?;
        require(
            event["source"].s() == source && event["owner"].s() == self.owner,
            "refused",
        )?;
        let origin = self.db.get(&format!("source/{source}"))?;
        require(
            event["account"] == origin["endpoint"]["accountId"],
            "refused",
        )?;
        let kind = event["kind"].s();
        require(
            matches!(kind, "question" | "approval" | "status" | "answered"),
            "refused",
        )?;
        if check("event", event).is_err() {
            self.reader_lost(source)?;
            return Err(Error("stale"));
        }
        let opening = matches!(kind, "question" | "approval");
        self.adapter(source, if opening { "asks" } else { "signals" })?;
        require(
            ask.is_some() == opening && link.is_some() == opening,
            "refused",
        )?;
        if overloaded && kind == "status" {
            return Ok(());
        }
        let log = self.log()?;
        let binding = format!("binding/{}", event["id"].s());
        if let Some(old) = log.iter().find(|e| e["id"] == event["id"]) {
            let saved = self.db.get(&binding)?;
            return require(
                old == &event.clone().with("ownerSequence", &old["ownerSequence"])
                    && ask == saved.has("ask").then_some(&saved["ask"])
                    && link
                        == ask
                            .and_then(|a| self.holds.get(a["id"].s()))
                            .map(String::as_str),
                "refused",
            );
        }
        let tx = self.db.begin()?;
        if let Some(a) = ask {
            check("ask", a)?;
            require(
                a["owner"] == event["owner"]
                    && a["source"] == event["source"]
                    && a["revision"] == event["revision"]
                    && a["sessionId"] == event["object"]
                    && valid_id(event["occurrence"].s())
                    && valid_id(a["id"].s()),
                "refused",
            )?;
            let p = &event["payload"];
            if kind == "question" {
                require(
                    a["kind"].s() == "question"
                        && p["question"] == a["title"]
                        && p["options"] == a["options"],
                    "refused",
                )?;
            } else {
                require(
                    a["kind"].s() == "permission"
                        && p["command"] == a["detail"]
                        && !a["options"].list().is_empty(),
                    "refused",
                )?;
            }
            require(
                !log.iter().any(|e| {
                    matches!(e["kind"].s(), "question" | "approval") && key(e) == key(event)
                }),
                "superseded",
            )?;
            if let Some(conn) = link {
                require(
                    valid_id(conn) && !self.holds.values().any(|l| l == conn),
                    "refused",
                )?;
            }
            self.db.open_ask(a)?;
            self.db
                .put(&binding, &obj!("ask"=>a,"held"=>link.is_some()))?;
        }
        let normalized = event.clone().with("ownerSequence", log.len() as i64 + 1);
        self.db.insert(&normalized)?;
        tx.commit()?;
        if let (Some(a), Some(conn)) = (ask, link) {
            self.holds.insert(a["id"].s().into(), conn.into());
        }
        if kind == "answered" {
            for e in log
                .iter()
                .filter(|e| key(e) == key(event) && e["revision"] == event["revision"])
            {
                let b = self.db.get(&format!("binding/{}", e["id"].s()))?;
                self.holds.remove(b["ask"]["id"].s());
            }
        }
        Ok(())
    }
    pub fn disconnect(&mut self, link: &str) {
        self.holds.retain(|_, conn| conn != link);
    }
    pub fn expire(&mut self, now: &str) -> Result<Vec<String>> {
        let mut returned = Vec::new();
        for (id, conn) in &self.holds {
            if !crate::wire::current(&self.db.stored_ask(id)?["expiresAt"], now)? {
                returned.push(conn.clone());
            }
        }
        for conn in &returned {
            self.disconnect(conn);
        }
        Ok(returned)
    }
    pub fn snapshot(&self, now: &str) -> Result<V> {
        let log = self.log()?;
        let mut items = BTreeMap::new();
        for e in &log {
            let k = key(e);
            match e["kind"].s() {
                "question" | "approval" => {
                    let b = self.db.get(&format!("binding/{}", e["id"].s()))?;
                    let a = &b["ask"];
                    check("ask", a)?;
                    let fresh = self.health(e["source"].s()).is_ok()
                        && (!b["held"].yes() || self.holds.contains_key(a["id"].s()))
                        && crate::wire::current(&a["expiresAt"], now)?;
                    let item = obj!("version"=>1,"key"=>&k,"kind"=>"ask","askId"=>&a["id"],"revision"=>&e["revision"],
                        "freshness"=>if fresh{"fresh"}else{"stale"},"identityEvidence"=>vec![e["id"].clone()]);
                    items.insert(k.to_string(), item);
                }
                "status"
                    if e["payload"]["state"].s() == "note"
                        && self.db.get(&format!("note/{}", e["id"].s()))? != V::Null =>
                {
                    let fresh = self.health(e["source"].s()).is_ok();
                    items.insert(k.to_string(),obj!("version"=>1,"key"=>&k,"kind"=>"note","lastMessage"=>&e["payload"]["lastMessage"],"revision"=>&e["revision"],"freshness"=>if fresh{"fresh"}else{"stale"},"identityEvidence"=>vec![e["id"].clone()]));
                }
                "answered" | "status"
                    if (e["kind"].s() == "answered" || e["payload"]["state"].s() == "closed")
                        && items
                            .get(&k.to_string())
                            .is_some_and(|i| i["revision"] == e["revision"]) =>
                {
                    items.remove(&k.to_string());
                }
                _ => {}
            }
        }
        let snapshot = obj!("version"=>1,"cursor"=>obj!(&self.owner=>log.len() as i64),"items"=>items.into_values().collect::<Vec<_>>());
        check("snapshot", &snapshot)?;
        Ok(snapshot)
    }
    pub fn detail(&self, k: &V, revision: i64, now: &str) -> Result<V> {
        self.health(k["source"].s())?;
        let snapshot = self.snapshot(now)?;
        let item = snapshot["items"]
            .list()
            .iter()
            .find(|i| &i["key"] == k && i["revision"].n() == revision)
            .ok_or(Error("superseded"))?;
        if item["kind"].s() == "note" {
            let note = self
                .db
                .get(&format!("note/{}", item["identityEvidence"].list()[0].s()))?;
            return Ok(obj!("key"=>k,"owner"=>&*self.owner,"note"=>note));
        }
        let a = self.db.stored_ask(item["askId"].s())?;
        require(crate::wire::current(&a["expiresAt"], now)?, "expired")?;
        require(item["freshness"].s() == "fresh", "stale")?;
        let card = self.db.get(&format!("card/{}", a["id"].s()))?;
        let mut detail = obj!("key"=>k,"owner"=>&*self.owner,"ask"=>a.without("returnPath"));
        if card != V::Null {
            let render = crate::adapters::render(&card);
            if render["openInSource"].yes() {
                detail = detail.clone().with(
                    "ask",
                    detail["ask"].clone().with("options", Vec::<V>::new()),
                );
            }
            detail = detail.with("render", render);
        }
        Ok(detail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn immediate_reopen_while_child_still_has_a_descriptor() {
        let dir = std::env::temp_dir().join(format!("anteroom-writer-test-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let core = Core::open(&dir, "owner").unwrap();
        let inherited = core.writer.try_clone().unwrap();
        drop(core);
        let reopen = Core::open(&dir, "owner");
        drop(inherited);
        std::fs::remove_dir_all(dir).unwrap();
        assert!(reopen.is_ok());
    }
}
