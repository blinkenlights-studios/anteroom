//! Agent identities are supplied by the transport. The roster is owner input only.
use crate::{
    policy::Peer,
    wire::{current, timestamp_ms},
    *,
};
use std::collections::{BTreeMap, BTreeSet};

pub struct Roster {
    chief: String,
    agents: BTreeMap<String, V>,
    goals: BTreeMap<String, V>,
}
fn object(v: &V) -> Result<&BTreeMap<String, V>> {
    if let V::Object(o) = v {
        Ok(o)
    } else {
        Err(Error("refused"))
    }
}
fn name(s: &str) -> bool {
    (1..=96).contains(&s.len())
        && s.as_bytes()[0].is_ascii_alphanumeric()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}
impl Roster {
    pub fn screen_roster(&self) -> V {
        let agents = self
            .agents
            .iter()
            .map(|(id, route)| {
                let source = match route["route"].s() {
                    "say" | "steer" => "infinitary",
                    "hermes" => "hermes",
                    _ => "unknown",
                };
                obj!("id"=>id.as_str(),"source"=>source)
            })
            .collect::<Vec<_>>();
        let goals = self.goals.iter().map(|(id, g)| {
            obj!("goalId"=>id.as_str(),"chief"=>&g["chief"],"members"=>&g["members"],"until"=>&g["until"])
        }).collect::<Vec<_>>();
        obj!("chief"=>self.chief.as_str(),"agents"=>agents,"goals"=>goals)
    }
    pub fn agents(&self) -> &BTreeMap<String, V> {
        &self.agents
    }
    fn grant(&self, who: &str, goal: &str) -> Result<&V> {
        let g = self.goals.get(goal).ok_or(Error("refused"))?;
        require(
            self.agents.contains_key(who)
                && (who == g["chief"].s() || g["members"].list().iter().any(|m| m.s() == who)),
            "refused",
        )?;
        Ok(g)
    }
    fn route(&self, m: &V, now: &str) -> Result<V> {
        let goal = m["goalId"].s();
        let g = self.grant(m["from"].s(), goal)?;
        require(
            current(&g["until"], now)? && current(&m["expiresAt"], now)?,
            "expired",
        )?;
        if m["to"].has("goal") {
            require(m["to"]["goal"].s() == goal && !m.has("replyTo"), "refused")?;
            return Ok(V::Null);
        }
        let target = m["to"]["agent"].s();
        if target == "president" {
            require(
                m["kind"].s() == "escalation" && m["urgency"].s() == "urgent",
                "refused",
            )?;
            return Ok(obj!("route"=>"president"));
        }
        self.grant(target, goal)?;
        require(target != m["from"].s(), "refused")?;
        Ok(self.agents[target].clone())
    }
}

fn visible(entry: &V) -> V {
    entry
        .clone()
        .without("route")
        .without("retryAt")
        .without("retryDelay")
        .without("turn")
}
fn message_key(id: &str) -> String {
    format!("agent-message/{id}")
}

impl Core {
    pub fn roster(&self, peer: Peer, config: &V) -> Result<Roster> {
        require(peer == Peer::Admin && config["version"].n() == 1, "refused")?;
        let agents = object(&config["agents"])?;
        let chief = config["chief"].s();
        require(
            agents.contains_key(chief)
                && agents
                    .iter()
                    .all(|(id, r)| name(id) && id != "president" && object(r).is_ok()),
            "refused",
        )?;
        let tx = self.db.begin()?;
        let mut goals = BTreeMap::new();
        for (id, g) in object(&config["goals"])? {
            let mut members = BTreeSet::new();
            require(
                name(id)
                    && matches!(g["members"], V::Array(_))
                    && g["members"]
                        .list()
                        .iter()
                        .all(|m| agents.contains_key(m.s()) && members.insert(m.s()))
                    && (1..=48).contains(&g["maxMessages"].n())
                    && (1..=48).contains(&g["maxTurns"].n()),
                "refused",
            )?;
            current(&g["until"], "1970-01-01T00:00:00Z")?;
            let key = format!("goal/{id}");
            let mut limits = self.db.get(&key)?;
            if limits == V::Null {
                limits = obj!("chief"=>chief,"maxMessages"=>&g["maxMessages"],"maxTurns"=>&g["maxTurns"],"until"=>&g["until"]);
                self.db.put(&key, &limits)?;
            }
            // Membership can be revoked on restart. Never reset the original budget.
            require(
                ["maxMessages", "maxTurns", "until"]
                    .iter()
                    .all(|k| limits[k] == g[k]),
                "refused",
            )?;
            goals.insert(id.clone(), limits.with("members", &g["members"]));
        }
        tx.commit()?;
        Ok(Roster {
            chief: chief.to_owned(),
            agents: agents.clone(),
            goals,
        })
    }
    fn transition(&self, entry: &V, state: &str) -> Result<()> {
        let m = &entry["message"];
        let seq = self.log()?.len() as i64 + 1;
        let event = obj!("version"=>1,"kind"=>"status","owner"=>&*self.owner,"ownerSequence"=>seq,
          "source"=>"agent-mailbox","account"=>"local","object"=>&m["goalId"],"occurrence"=>&m["id"],
          "revision"=>1,"id"=>format!("agent/{seq}"),"payload"=>obj!("state"=>state));
        check("event", &event)?;
        self.db.put(&message_key(m["id"].s()), entry)?;
        self.db.insert(&event)
    }
    fn agent_effects(&self) -> Result<()> {
        require(
            self.db.get("breaker")? == V::Bool(false) && !self.db.stale(&self.owner)?,
            "refused",
        )
    }
    pub fn post(&self, r: &Roster, who: &str, m: &V, now: &str) -> Result<V> {
        check("agent-message", m)?;
        let id = m["id"].s();
        let goal = m["goalId"].s();
        require(who == m["from"].s(), "refused")?;
        let g = r.grant(who, goal)?;
        let tx = self.db.begin()?;
        let old = self.db.get(&message_key(id))?;
        if old != V::Null {
            require(&old["message"] == m, "refused")?;
            return Ok(visible(&old));
        }
        self.agent_effects()?;
        let route = r.route(m, now)?;
        let key = format!("thread/{goal}");
        let thread = self.db.get(&key)?;
        let mut ids = thread["ids"].list().to_vec();
        let turns = thread["turns"].n().max(0) + i64::from(thread["sender"].s() != who);
        require((ids.len() as i64) < g["maxMessages"].n(), "message cap")?;
        require(turns <= g["maxTurns"].n(), "turn cap")?;
        if m.has("replyTo") {
            let prev = self.db.get(&message_key(m["replyTo"].s()))?;
            let p = &prev["message"];
            require(
                p["goalId"].s() == goal
                    && p["to"]["agent"].s() == who
                    && m["to"]["agent"] == p["from"]
                    && !prev.has("answer"),
                "refused",
            )?;
            self.transition(&prev.with("answer", id), "reply seen")?;
        }
        ids.push(id.into());
        self.db
            .put(&key, &obj!("ids"=>ids,"turns"=>turns,"sender"=>who))?;
        let entry = obj!("message"=>m,"delivery"=>"recorded","pickedUp"=>false,"route"=>route);
        self.transition(&entry, "recorded")?;
        tx.commit()?;
        Ok(visible(&entry))
    }
    pub fn read_thread(&self, r: &Roster, who: &str, goal: &str, now: &str) -> Result<V> {
        let g = r.grant(who, goal)?;
        self.thread(g, goal, Some((who, now)))
    }
    pub fn screen_thread(&self, r: &Roster, goal: &str) -> Result<V> {
        let g = r.goals.get(goal).ok_or(Error("refused"))?;
        self.thread(g, goal, None)
    }
    fn thread(&self, g: &V, goal: &str, pickup: Option<(&str, &str)>) -> Result<V> {
        let tx = self.db.begin()?;
        let mut messages = vec![];
        for id in self.db.get(&format!("thread/{goal}"))?["ids"].list() {
            let mut e = self.db.get(&message_key(id.s()))?;
            if let Some((who, now)) = pickup
                && e["message"]["to"]["agent"].s() == who
                && !e["pickedUp"].yes()
                && current(&e["message"]["expiresAt"], now)?
                && current(&g["until"], now)?
            {
                e = e.with("pickedUp", true);
                self.transition(&e, "picked up")?;
            }
            let mut row = visible(&e);
            if matches!(
                e["message"]["kind"].s(),
                "request" | "commission" | "escalation"
            ) {
                // Project from existing evidence so older threads need no migration.
                let (id, body) = if e.has("presidentAnswer") {
                    (
                        self.db.winner(e["askId"].s())?,
                        e["presidentAnswer"].clone(),
                    )
                } else if e.has("answer") {
                    let reply = self.db.get(&message_key(e["answer"].s()))?;
                    (e["answer"].clone(), reply["message"]["body"].clone())
                } else {
                    (V::Null, V::Null)
                };
                row = row
                    .with("answered", body != V::Null)
                    .with("answerId", id)
                    .with("answerBody", body);
            }
            messages.push(row);
        }
        tx.commit()?;
        Ok(obj!("goalId"=>goal,"chief"=>&g["chief"],"members"=>&g["members"],"messages"=>messages))
    }
    fn dispatchable(&self, r: &Roster, id: &str, now: &str) -> Result<V> {
        self.agent_effects()?;
        let entry = self.db.get(&message_key(id))?;
        require(
            matches!(entry["delivery"].s(), "recorded" | "blocked")
                && !entry["pickedUp"].yes()
                && !entry.has("answer")
                && entry["route"] != V::Null
                && (!entry.has("retryAt") || timestamp_ms(&now.into())? >= entry["retryAt"].n())
                && r.route(&entry["message"], now)? == entry["route"],
            "refused",
        )?;
        Ok(entry)
    }
    pub fn pending_messages(&self, r: &Roster, now: &str) -> Result<Vec<V>> {
        let mut pending = vec![];
        for goal in r.goals.keys() {
            for id in self.db.get(&format!("thread/{goal}"))?["ids"].list() {
                match self.dispatchable(r, id.s(), now) {
                    Ok(e) => pending.push(e),
                    Err(Error("expired" | "refused")) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        pending.sort_by_key(|e| e["message"]["urgency"].s() != "urgent");
        Ok(pending)
    }
    pub fn block_steer(&self, r: &Roster, id: &str, now: &str) -> Result<()> {
        let tx = self.db.begin()?;
        let entry = self.dispatchable(r, id, now)?;
        require(entry["route"]["route"].s() == "steer", "refused")?;
        let delay = (entry["retryDelay"].n() * 2).clamp(3, 60);
        let retry_at = timestamp_ms(&now.into())? + delay * 1000;
        let blocked = entry
            .with("delivery", "blocked")
            .with("retryDelay", delay)
            .with("retryAt", retry_at);
        self.transition(&blocked, "blocked")?;
        tx.commit()?;
        Ok(())
    }
    pub fn mark_launch(&self, r: &Roster, id: &str, now: &str) -> Result<()> {
        let tx = self.db.begin()?;
        let entry = self.dispatchable(r, id, now)?;
        let launched = entry
            .without("retryAt")
            .without("retryDelay")
            .with("delivery", "unknown");
        self.transition(&launched, "launch")?;
        tx.commit()?;
        Ok(())
    }
    /// `turn` is the host's admission to follow until it settles, or null.
    pub fn accepted(&self, id: &str, state: &str, turn: &V) -> Result<()> {
        require(matches!(state, "rung" | "queued" | "inbox"), "refused")?;
        let tx = self.db.begin()?;
        let mut entry = self.db.get(&message_key(id))?;
        require(entry["delivery"].s() == "unknown", "refused")?;
        if *turn != V::Null {
            entry = entry.with("turn", turn);
        }
        self.transition(&entry.with("delivery", state), state)?;
        tx.commit()?;
        Ok(())
    }
    /// Admitted host turns still worth following: not picked up, answered or expired.
    pub fn open_turns(&self, r: &Roster, now: &str) -> Result<Vec<V>> {
        let mut open = vec![];
        for (goal, g) in &r.goals {
            for id in self.db.get(&format!("thread/{goal}"))?["ids"].list() {
                let e = self.db.get(&message_key(id.s()))?;
                if e.has("turn")
                    && matches!(e["delivery"].s(), "rung" | "queued")
                    && !e["pickedUp"].yes()
                    && !e.has("answer")
                    && current(&e["message"]["expiresAt"], now)?
                    && current(&g["until"], now)?
                {
                    open.push(e);
                }
            }
        }
        Ok(open)
    }
    /// A settled host turn. `error` marks the wake failed. Nothing is resent.
    pub fn turn_settled(&self, id: &str, error: Option<&str>) -> Result<()> {
        let tx = self.db.begin()?;
        let entry = self.db.get(&message_key(id))?;
        require(
            entry.has("turn") && matches!(entry["delivery"].s(), "rung" | "queued"),
            "refused",
        )?;
        let entry = entry.without("turn");
        match error {
            Some(e) => {
                require((1..=120).contains(&e.chars().count()), "refused")?;
                let failed = entry.with("delivery", "failed").with("routeError", e);
                self.transition(&failed, "failed")?;
            }
            None => self.db.put(&message_key(id), &entry)?,
        }
        tx.commit()?;
        Ok(())
    }
}

// A local escalation and its wake stub cannot be separated by a crash.
pub const INBOX: &str = "inbox";
use crate::store::{AskStore, Journal, Store};
impl Core {
    pub fn escalate(&self, r: &Roster, id: &str, now: &str) -> Result<()> {
        self.health(INBOX)?;
        let tx = self.db.begin()?;
        let entry = self.dispatchable(r, id, now)?;
        let m = &entry["message"];
        require(m["to"]["agent"].s() == "president", "refused")?;
        let goal = m["goalId"].s();
        let until = &r.grant(m["from"].s(), goal)?["until"];
        let expires = if current(until, m["expiresAt"].s())? {
            &m["expiresAt"]
        } else {
            until
        };
        let ask_id = format!("urgent-{id}");
        let title = format!("{} asks about {}", m["from"].s(), goal);
        let ask = obj!("version"=>1,"id"=>&*ask_id,"source"=>INBOX,"owner"=>&*self.owner,"sessionId"=>goal,"returnPath"=>id,
            "kind"=>"question","title"=>&*title,"detail"=>&m["body"],"revision"=>1,"expiresAt"=>expires,"options"=>vec![]);
        self.db.open_ask(&ask)?;
        let seq = self.log()?.len() as i64 + 1;
        let event_id = format!("escalation/{seq}");
        let e = obj!("version"=>1,"owner"=>&*self.owner,"ownerSequence"=>seq,"id"=>&*event_id,"source"=>INBOX,
            "account"=>&self.db.get("source/inbox")?["endpoint"]["accountId"],"object"=>goal,"occurrence"=>&*ask_id,
            "revision"=>1,"kind"=>"question","payload"=>obj!("question"=>title,"options"=>vec![]));
        check("event", &e)?;
        self.db.insert(&e)?;
        self.db.put(
            &format!("binding/{event_id}"),
            &obj!("ask"=>ask,"held"=>false),
        )?;
        self.transition(
            &entry
                .with("delivery", "inbox")
                .with("push", "stub")
                .with("askId", ask_id),
            "inbox",
        )?;
        tx.commit()?;
        Ok(())
    }
}
impl Store {
    pub fn answer_escalation(&self, op: &V) -> Result<V> {
        let tx = self.begin()?;
        let t = &op["target"];
        let id = t["returnPath"].s();
        let entry = self.get(&message_key(id))?;
        let op_id = op["id"].s();
        require(
            entry["delivery"].s() == "inbox"
                && entry["askId"] == t["occurrence"]
                && t["source"].s() == INBOX
                && self.winner(entry["askId"].s())?.s() == op_id
                && self.get(&format!("claim/{op_id}"))?["op"] == *op,
            "refused",
        )?;
        let owner = self.get("owner")?;
        let seq = self.events(owner.s())?.len() as i64 + 1;
        let e = obj!("version"=>1,"kind"=>"answered","owner"=>owner,"ownerSequence"=>seq,"source"=>INBOX,
            "account"=>&t["account"],"object"=>&t["object"],"occurrence"=>&t["occurrence"],"revision"=>1,
            "id"=>format!("inbox/{seq}"),"payload"=>obj!("operationId"=>op_id));
        check("event", &e)?;
        self.insert(&e)?;
        self.put(
            &message_key(id),
            &entry.with("presidentAnswer", &op["payload"]["text"]),
        )?;
        let proof = crate::delivery::proof("picked up", "local goal thread");
        self.put(&format!("inbox-receipt/{op_id}"), &proof)?;
        tx.commit()?;
        Ok(proof)
    }
}
