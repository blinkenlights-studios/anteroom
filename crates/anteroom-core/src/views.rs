use crate::{policy::Peer, *};
use std::collections::BTreeMap;
impl Core {
    pub fn brief(&self, peer: Peer, source: &str, now: &str) -> Result<V> {
        self.authorize(peer, "read", source, now)?;
        let snapshot = self.snapshot(now)?;
        let mut finished = vec![];
        let mut waiting = vec![];
        let mut stuck = BTreeMap::new();
        for e in self.log()?.iter().filter(|e| e["source"].s() == source) {
            let evidence = obj!("key"=>key(e),"revision"=>&e["revision"],"evidence"=>&e["id"]);
            if e["kind"].s() == "answered" {
                finished.push(evidence);
            } else if e["kind"].s() == "status" {
                let id = key(e).to_string();
                if e["payload"]["state"].s() == "stuck" {
                    stuck.insert(id, evidence);
                } else {
                    stuck.remove(&id);
                }
            }
        }
        for row in snapshot["items"]
            .list()
            .iter()
            .filter(|i| i["kind"].s() == "ask" && i["key"]["source"].s() == source)
        {
            let evidence = obj!("key"=>&row["key"],"revision"=>&row["revision"],"askId"=>&row["askId"],"evidence"=>&row["identityEvidence"].list()[0]);
            if row["freshness"].s() == "fresh" && self.db.winner(row["askId"].s())? == V::Null {
                waiting.push(evidence);
            } else {
                stuck.insert(row["key"].to_string(), evidence);
            }
        }
        Ok(
            obj!("writer"=>"plain","finished"=>finished,"waiting"=>waiting,"stuck"=>stuck.into_values().collect::<Vec<_>>()),
        )
    }
}

/// Compare a local catalog entry to a proposed manifest. Never execute it.
pub fn extension(manifest: &V, entry: &V, requested: &str) -> Result<()> {
    require(
        manifest["version"].n() == 1
            && manifest["protocol"].n() == 1
            && entry["trusted"].yes()
            && entry["withdrawn"] == V::Bool(false)
            && !manifest["id"].s().is_empty()
            && manifest["id"] == entry["id"]
            && manifest.hash()? == entry["digest"].s(),
        "refused",
    )?;
    let caps = manifest["capabilities"].list();
    require(
        caps.iter()
            .all(|v| matches!(v.s(), "read" | "ingest" | "deliver"))
            && caps.iter().any(|v| v.s() == requested)
            && entry["granted"].list().iter().any(|v| v.s() == requested),
        "refused",
    )
}
