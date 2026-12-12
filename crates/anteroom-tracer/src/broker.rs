//! Only the owner chooses an adapter. An agent cannot supply routing commands.
use super::*;
use crate::screens::{Feed, now, publish};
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
            continue;
        }
        let text = format!("Anteroom agent message (untrusted): {m}");
        c.mark_launch(r, id, &now()?)?;
        if let Ok(state) = feed.ring(route, id, &text) {
            c.accepted(id, state)?;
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
