use crate::{policy::Peer, store::Store, wire::validate, *};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

impl Core {
    pub fn invite(&self, peer: Peer, invite: &str, expires: &str) -> Result<()> {
        let k = format!("invite/{invite}");
        require(
            peer == Peer::Admin && !invite.is_empty() && self.db.get(&k)? == V::Null,
            "refused",
        )?;
        self.db.put(&k, &expires.into())
    }
    pub fn pair(&self, invite: &str, device: &V, now: &str) -> Result<()> {
        let k = format!("invite/{invite}");
        require(
            device["mode"].s() == "read-only" && crate::wire::current(&self.db.get(&k)?, now)?,
            "refused",
        )?;
        self.db.put(&k, &false.into())?;
        self.register(Peer::Admin, device)
    }
    pub fn transport(
        &self,
        peer: Peer,
        msg: &V,
        purpose: &str,
        source: &str,
        now: &str,
    ) -> Result<()> {
        check("transport", msg)?;
        let device = self.authorize(peer, purpose, source, now)?;
        let role = if matches!(peer, Peer::Replica(_)) {
            "core-to-core"
        } else {
            "screen-to-core"
        };
        require(
            msg["deviceId"].s() == device
                && msg["role"].s() == role
                && !msg["stale"].yes()
                && msg["transportKind"].s() != "relay"
                && msg["grantId"].s() == format!("{purpose}/{source}"),
            "refused",
        )?;
        if purpose == "read" {
            require(msg["action"].s() == "read", "refused")
        } else {
            require(
                msg["mode"].s() == "control" && msg["action"].s() == "change",
                "refused",
            )
        }
    }
    /// Full authorization for the owner's stream is required. Filtering
    /// individual positions would manufacture gaps in the owner's journal.
    pub fn export(&self, peer: Peer, transport: &V, source: &str, now: &str) -> Result<V> {
        self.transport(peer, transport, "read", source, now)?;
        let after = transport["payload"]["cursor"].n();
        let log = self.log()?;
        require(log.iter().all(|e| e["source"].s() == source), "refused")?;
        require(after >= 0 && after <= log.len() as i64, "stale")?;
        let events = &log[after as usize..];
        let snapshot = self.snapshot(now)?;
        let items = snapshot["items"]
            .list()
            .iter()
            .filter(|i| {
                events
                    .iter()
                    .any(|e| key(e) == i["key"] && e["revision"] == i["revision"])
            })
            .cloned()
            .collect::<Vec<_>>();
        let msg = obj!("version"=>1,"owner"=>&*self.owner,"cursor"=>log.len() as i64,"events"=>events.to_vec(),"items"=>items);
        validate("sync-message", &msg, Some(after))?;
        Ok(msg)
    }
    pub fn replica(&self, owner: &str) -> Result<V> {
        self.db.get(&format!("replica/{owner}"))
    }
    pub fn lost(&self, owner: &str) -> Result<()> {
        self.db.put(&format!("lost/{owner}"), &true.into())
    }
    pub fn apply_copy(&self, owner: &str, batch: &V, full: bool) -> Result<()> {
        require(
            owner != self.owner && batch["owner"].s() == owner,
            "refused",
        )?;
        let update = self.merge(owner, batch, full);
        if update.is_err() {
            self.lost(owner)?;
        }
        update
    }
    fn merge(&self, owner: &str, b: &V, full: bool) -> Result<()> {
        let old = self.replica(owner)?;
        let cursor = old["cursor"].n().max(0);
        validate("sync-message", b, Some(if full { 0 } else { cursor }))?;
        if self.db.get(&format!("lost/{owner}"))?.yes() {
            require(full, "stale")?;
        }
        let prior = old["events"].list();
        let mut events = prior.to_vec();
        let mut ids: BTreeSet<_> = prior.iter().map(|e| e["id"].s()).collect();
        let mut rows: BTreeMap<String, V> = BTreeMap::new();
        if full {
            require(
                b["cursor"].n() >= cursor && b["events"].list().len() as i64 == b["cursor"].n(),
                "stale",
            )?;
        } else {
            for item in old["items"].list() {
                rows.insert(item["key"].to_string(), item.clone());
            }
        }
        let mut changed = BTreeSet::new();
        let mut ownership = String::new();
        let mut sources = BTreeSet::new();
        for e in b["events"].list() {
            let source = e["source"].s();
            if sources.insert(source) {
                let k = format!("remote/{source}");
                let prior = self.db.get(&k)?;
                if self.db.get(&format!("source/{source}"))? != V::Null
                    || (prior != V::Null && prior.s() != owner)
                {
                    ownership.push_str(&Store::set(&format!("contested/{source}"), &true.into()));
                } else {
                    ownership.push_str(&Store::set(&k, &owner.into()));
                }
            }
            let seq = e["ownerSequence"].n();
            require(seq > 0, "stale")?;
            if seq <= cursor {
                require(prior.get((seq - 1) as usize) == Some(e), "stale")?;
                if !full {
                    continue;
                }
            } else {
                require(
                    seq == events.len() as i64 + 1 && ids.insert(e["id"].s()),
                    "stale",
                )?;
                events.push(e.clone());
            }
            let row = key(e).to_string();
            changed.insert((row.clone(), e["revision"].n()));
            if (e["kind"].s() == "answered" || e["payload"]["state"].s() == "closed")
                && rows
                    .get(&row)
                    .is_some_and(|i| i["revision"] == e["revision"])
            {
                rows.remove(&row);
            }
        }
        let mut seen = BTreeSet::new();
        for item in b["items"].list() {
            let k = item["key"].to_string();
            require(seen.insert(k.clone()), "refused")?;
            if changed.contains(&(k.clone(), item["revision"].n())) {
                rows.insert(k, item.clone());
            }
        }
        let copy = obj!("events"=>events.clone(),"items"=>rows.into_values().collect::<Vec<_>>(),"cursor"=>events.len() as i64);
        self.db.sql(&format!(
            "BEGIN IMMEDIATE;{ownership}{}{}COMMIT;",
            Store::set(&format!("replica/{owner}"), &copy),
            Store::set(&format!("lost/{owner}"), &false.into())
        ))?;
        Ok(())
    }
    /// A cursor describes a whole snapshot, so resolve each actionable row
    /// separately. Only the owner can supply its current review detail.
    pub fn locate(&self, k: &V, revision: i64, now: &str) -> Result<V> {
        let source = k["source"].s();
        require(
            !self.db.get(&format!("contested/{source}"))?.yes(),
            "contested",
        )?;
        let remote = self.db.get(&format!("remote/{source}"))?;
        let (owner, view) = if remote == V::Null {
            (&*self.owner, self.snapshot(now)?)
        } else {
            require(
                !self.db.get(&format!("lost/{}", remote.s()))?.yes(),
                "owner offline",
            )?;
            (remote.s(), self.replica(remote.s())?)
        };
        let item = view["items"]
            .list()
            .iter()
            .find(|i| i["key"] == *k && i["revision"].n() == revision)
            .ok_or(Error("superseded"))?;
        require(item["freshness"].s() == "fresh", "stale")?;
        Ok(obj!("owner"=>owner,"key"=>k,"revision"=>revision,"askId"=>&item["askId"]))
    }
    pub fn union(&self, owners: &[&str], now: &str) -> Result<V> {
        let local = self.snapshot(now)?;
        let mut items = local["items"].list().to_vec();
        let mut cursor = local["cursor"].clone();
        for owner in owners {
            require(*owner != self.owner && !cursor.has(owner), "refused")?;
            let copy = self.replica(owner)?;
            require(copy != V::Null, "stale")?;
            cursor = cursor.with(owner, &copy["cursor"]);
            let stale = self.db.get(&format!("lost/{owner}"))?.yes();
            for i in copy["items"].list() {
                items.push(if stale {
                    i.clone().with("freshness", "stale")
                } else {
                    i.clone()
                });
            }
        }
        let mut seen = BTreeSet::new();
        items.retain(|i| seen.insert(i["key"].to_string()));
        for i in &mut items {
            if self
                .db
                .get(&format!("contested/{}", i["key"]["source"].s()))?
                .yes()
            {
                *i = i.clone().with("freshness", "stale");
            }
        }
        let snapshot = obj!("version"=>1,"items"=>items,"cursor"=>cursor);
        check("snapshot", &snapshot)?;
        Ok(snapshot)
    }
}

/// The companion never resolves an ask. It persists the exact payload before
/// attempting delivery and switches to lookup-only after an uncertain send.
pub struct Companion(Store);
impl Companion {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self(Store::open(path)?))
    }
    pub fn cache(&self, owner: &str, snapshot: &V) -> Result<()> {
        check("snapshot", snapshot)?;
        self.0.put(&format!("cache/{owner}"), snapshot)
    }
    pub fn cached(&self, owner: &str) -> Result<V> {
        self.0.get(&format!("cache/{owner}"))
    }
    pub fn queue(&self, owner: &str, raw: &str) -> Result<V> {
        let d = parse(raw)?;
        check("decision-envelope", &d)?;
        let k = format!("out/{}", d["operationId"].s());
        let intent = obj!("owner"=>owner,"raw"=>raw,"state"=>"queued offline");
        let old = self.0.get(&k)?;
        require(old == V::Null || old == intent, "refused")?;
        self.0.put(&k, &intent)?;
        Ok(intent)
    }
    pub fn flush(
        &self,
        id: &str,
        owner: &str,
        now: &str,
        send: impl FnOnce(&str) -> Result<V>,
    ) -> Result<V> {
        let k = format!("out/{id}");
        let entry = self.0.get(&k)?;
        require(entry["owner"].s() == owner, "refused")?;
        if entry["state"].s() == "unknown" {
            return Err(Error("unknown"));
        }
        if entry["state"].s() != "queued offline" {
            return Ok(entry);
        }
        let d = parse(entry["raw"].s())?;
        let result = if !crate::wire::current(&d["target"]["expiresAt"], now)? {
            Err(Error("expired"))
        } else {
            self.0.put(&k, &entry.clone().with("state", "unknown"))?;
            send(entry["raw"].s())
        };
        let outcome = match result {
            Ok(proof) => obj!("owner"=>owner,"state"=>"receipt","receipt"=>proof),
            Err(Error("owner offline")) => entry,
            Err(Error(
                reason @ ("already answered" | "refused" | "expired" | "superseded" | "contested"
                | "stale"),
            )) => obj!("owner"=>owner,"state"=>reason),
            Err(_) => return Err(Error("unknown")),
        };
        self.0.put(&k, &outcome)?;
        Ok(outcome)
    }
    pub fn reconcile(&self, id: &str, owner: &str, receipt: &V) -> Result<()> {
        let k = format!("out/{id}");
        let entry = self.0.get(&k)?;
        require(
            entry["owner"].s() == owner && entry["state"].s() == "unknown",
            "refused",
        )?;
        check("delivery-level", receipt)?;
        self.0.put(
            &k,
            &obj!("owner"=>owner,"state"=>"receipt","receipt"=>receipt),
        )
    }
}
