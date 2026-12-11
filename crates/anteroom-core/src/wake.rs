use crate::{policy::Peer, wire::current, *};

/// A bounded, volatile relay model. The fixture never receives a decoder.
pub struct Relay {
    limit: usize,
    cursor: i64,
    entries: Vec<V>,
}
impl Relay {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            cursor: 0,
            entries: vec![],
        }
    }
    pub fn purge(&mut self, now: &str) -> usize {
        let n = self.entries.len();
        self.entries
            .retain(|v| current(&v["expiresAt"], now).unwrap_or(false));
        n - self.entries.len()
    }
    fn allowed(c: &Core, peer: Peer, e: &V, now: &str) -> Result<()> {
        let device = c.authorize(peer, "read", e["scope"].s(), now)?;
        require(
            device == e["deviceId"].s() && matches!(peer, Peer::Reader(_)),
            "refused",
        )
    }
    pub fn enqueue(&mut self, c: &Core, peer: Peer, e: &V, now: &str) -> Result<V> {
        check("relay-envelope", e)?;
        Self::allowed(c, peer, e, now)?;
        self.purge(now);
        require(current(&e["expiresAt"], now)?, "expired")?;
        require(
            e["state"].s() == "stored"
                && e["sealedPayload"].s().len() <= 4096
                && self.entries.len() < self.limit
                && !self.entries.iter().any(|v| {
                    v["envelopeId"] == e["envelopeId"] || v["receiptId"] == e["receiptId"]
                }),
            "refused",
        )?;
        self.cursor += 1;
        let entry = e.clone().with("cursor", self.cursor);
        self.entries.push(entry.clone());
        Ok(entry)
    }
    pub fn resume(
        &mut self,
        c: &Core,
        peer: Peer,
        source: &str,
        after: i64,
        now: &str,
    ) -> Result<Vec<V>> {
        self.purge(now);
        let device = c.authorize(peer, "read", source, now)?;
        require(
            matches!(peer, Peer::Reader(_)) && (0..=self.cursor).contains(&after),
            "refused",
        )?;
        Ok(self
            .entries
            .iter()
            .filter(|e| {
                e["scope"].s() == source && e["deviceId"].s() == device && e["cursor"].n() > after
            })
            .cloned()
            .collect())
    }
    pub fn update(&mut self, c: &Core, peer: Peer, receipt: &V, now: &str) -> Result<V> {
        check("relay-envelope", receipt)?;
        Self::allowed(c, peer, receipt, now)?;
        self.purge(now);
        require(current(&receipt["expiresAt"], now)?, "expired")?;
        let old = self
            .entries
            .iter_mut()
            .find(|e| e["envelopeId"] == receipt["envelopeId"])
            .ok_or(Error("refused"))?;
        let next = receipt["state"].s();
        require(
            matches!(
                (old["state"].s(), next),
                ("stored", "displayed" | "collected") | ("displayed", "collected")
            ) && old.clone().with("state", next) == *receipt,
            "refused",
        )?;
        self.cursor += 1;
        *old = receipt.clone().with("cursor", self.cursor);
        Ok(old.clone())
    }
}
