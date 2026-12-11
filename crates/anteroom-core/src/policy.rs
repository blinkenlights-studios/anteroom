use crate::{
    intake::valid_id,
    store::{Store, q},
    *,
};

/// Assigned by the transport, never decoded from a request.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Peer<'a> {
    Admin,
    Intake(&'a str),
    Reader(&'a str),
    Screen(&'a str),
    Replica(&'a str),
}

fn grant_key(device: &str, purpose: &str, source: &str) -> String {
    format!(
        "grant/{}",
        V::Array(vec![device.into(), purpose.into(), source.into()])
    )
}
impl Core {
    pub fn register(&self, peer: Peer, device: &V) -> Result<()> {
        require(peer == Peer::Admin, "refused")?;
        check("device", device)?;
        let id = device["id"].s();
        require(
            valid_id(id)
                && !device["revoked"].yes()
                && !self.db.get(&format!("revoked/{id}"))?.yes(),
            "refused",
        )?;
        let k = format!("device/{id}");
        let old = self.db.get(&k)?;
        require(old == V::Null || &old == device, "refused")?;
        self.db.put(&k, device)
    }
    pub fn revoke(&self, peer: Peer, id: &str) -> Result<()> {
        require(peer == Peer::Admin, "refused")?;
        self.db.put(&format!("revoked/{id}"), &true.into())
    }
    pub fn grant(&self, peer: Peer, id: &str, purpose: &str, g: &V) -> Result<()> {
        require(
            peer == Peer::Admin
                && matches!(
                    purpose,
                    "read" | "decide" | "reply" | "follow-up" | "create"
                ),
            "refused",
        )?;
        check("grant-and-policy", g)?;
        require(
            (purpose == "read") == (g["action"].s() == "read")
                && g["destination"].s() == self.owner,
            "refused",
        )?;
        let k = grant_key(id, purpose, g["target"].s());
        let old = self.db.get(&k)?;
        require(!old["revoked"].yes(), "refused")?;
        // Preserve every grant revision. The current record only points at the latest policy.
        self.db.sql(&format!(
            "BEGIN IMMEDIATE; CREATE TABLE IF NOT EXISTS grants(k TEXT,raw TEXT);
            INSERT INTO grants VALUES({},{});{}COMMIT;",
            q(&k),
            q(&g.to_string()),
            Store::set(&k, g)
        ))?;
        Ok(())
    }
    pub fn breaker(&self, peer: Peer, hold: bool) -> Result<()> {
        require(peer == Peer::Admin, "refused")?;
        self.db.put("breaker", &hold.into())
    }
    pub fn authorize(&self, peer: Peer, purpose: &str, source: &str, now: &str) -> Result<String> {
        let id = match (peer, purpose) {
            (Peer::Reader(id) | Peer::Replica(id), "read") => id,
            (Peer::Screen(id), "decide" | "reply" | "follow-up" | "create") => id,
            _ => return Err(Error("refused")),
        };
        let device = self.db.get(&format!("device/{id}"))?;
        check("device", &device)?;
        require(
            device["id"].s() == id
                && !device["revoked"].yes()
                && !self.db.get(&format!("revoked/{id}"))?.yes()
                && crate::wire::current(&device["expiresAt"], now)?,
            "refused",
        )?;
        let g = self.db.get(&grant_key(id, purpose, source))?;
        check("grant-and-policy", &g)?;
        require(
            g["target"].s() == source
                && g["destination"].s() == self.owner
                && !g["revoked"].yes()
                && crate::wire::current(&g["expiresAt"], now)?,
            "refused",
        )?;
        if purpose != "read" {
            require(
                device["mode"].s() == "control"
                    && g["action"].s() == "change"
                    && self.db.get("breaker")? == V::Bool(false),
                "refused",
            )?;
        } else {
            require(g["action"].s() == "read", "refused")?;
        }
        Ok(id.into())
    }
}
