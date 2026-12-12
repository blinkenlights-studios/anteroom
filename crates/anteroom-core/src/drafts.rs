use crate::{
    delivery::{Route, Submission},
    policy::Peer,
    *,
};

pub fn reviewed(d: &V) -> Result<V> {
    let fields = d.clone().without("reviewed").without("hash");
    let signed = fields
        .clone()
        .with("hash", fields.hash()?)
        .with("reviewed", true);
    check("draft", &signed)?;
    Ok(signed)
}
#[derive(Default)]
pub struct Voice {
    active: Option<V>,
}
impl Voice {
    pub fn apply(&mut self, message: &V, d: &mut V) -> Result<()> {
        check("voice-message", message)?;
        let b = &message["binding"];
        require(
            b["fieldVersion"] == d["revision"]
                && ["fieldId", "session", "recipient", "occurrence", "askId"]
                    .iter()
                    .all(|k| b[k] == d[k]),
            "stale",
        )?;
        if message["kind"].s() == "begin" {
            self.active = Some(message.clone());
            return Ok(());
        }
        let begin = self.active.as_ref().ok_or(Error("stale"))?;
        require(
            begin["utteranceId"] == message["utteranceId"] && begin["binding"] == *b,
            "stale",
        )?;
        self.active = None;
        if message["kind"].s() == "final" {
            let fields = d.clone().with("text", &message["text"]).without("choice");
            *d = reviewed(&fields)?.with("reviewed", false);
        }
        Ok(())
    }
}
impl Core {
    /// A reviewed reply uses a distinct message from the one-shot decision.
    pub fn send_draft(
        &mut self,
        peer: Peer,
        raw: &str,
        now: &str,
        route: &mut dyn Route,
    ) -> Result<V> {
        let request = parse(raw)?;
        let draft = &request["draft"];
        let id = request["operationId"].s();
        require(
            request["version"].n() == 1 && !id.is_empty() && reviewed(draft)? == *draft,
            "refused",
        )?;
        let source = draft["recipient"].s();
        let session = &draft["session"];
        let follow = draft["kind"].s() == "follow-up";
        let purpose = if follow { "follow-up" } else { "reply" };
        let device = self.authorize(peer, purpose, source, now)?;
        if let Some(result) = self.repeated(id, raw, &device)? {
            return Ok(result);
        }
        require(crate::wire::current(&draft["expiresAt"], now)?, "expired")?;
        let origin = self.db.get(&format!("source/{source}"))?;
        let mut target = obj!("source"=>source,"account"=>&origin["endpoint"]["accountId"],"object"=>session,"session"=>session);
        let mut payload = obj!("text"=>&draft["text"]);
        let mut op = obj!("version"=>1,"id"=>id,"action"=>purpose,"state"=>"recorded","draftHash"=>&draft["hash"],"deliveryLevel"=>"recorded");
        if follow {
            require(
                session == &origin["endpoint"]["targetId"] && !draft["text"].s().is_empty(),
                "refused",
            )?;
        } else {
            target = target.with("occurrence", &draft["occurrence"]);
            let detail = self.detail(&key(&target), draft["revision"].n(), now)?;
            let a = &detail["ask"];
            require(
                a["id"] == draft["askId"]
                    && a["kind"].s() == "question"
                    && a["title"] == draft["question"]
                    && a["expiresAt"] == draft["expiresAt"],
                "superseded",
            )?;
            let stored = self.db.stored_ask(a["id"].s())?;
            target = target.with("returnPath", &stored["returnPath"]);
            if draft.has("choice") {
                payload = payload.with("choice", &draft["choice"]);
            }
            require(
                payload.has("choice") || !payload["text"].s().is_empty(),
                "refused",
            )?;
            op=op.with("sourceContext",obj!("offer"=>&a["id"],"options"=>&a["options"],"lifecycle"=>"open",
                "answers"=>&payload,"reviewRevision"=>&a["revision"],"expiresAt"=>&a["expiresAt"],"canonicalHash"=>detail.hash()?));
        }
        self.submit(
            &Submission {
                raw,
                purpose,
                peer,
                now,
                fail: "",
            },
            &op.with("target", target).with("payload", payload),
            route,
        )
    }
    pub fn create_task(
        &self,
        peer: Peer,
        request: &V,
        current: &V,
        now: &str,
        route: &mut dyn Route,
    ) -> Result<V> {
        let preview = &request["preview"];
        let id = request["commandId"].s();
        let source = preview["destination"].s();
        let device = self.authorize(peer, "create", source, now)?;
        self.health(source)?;
        self.adapter(source, "sends")?;
        let enrolled = self.db.get(&format!("source/{source}"))?;
        require(
            !id.is_empty()
                && request["version"].n() == 1
                && request["actor"].s() == "person"
                && preview["revision"].n() >= 0
                && preview["account"] == enrolled["endpoint"]["accountId"]
                && matches!(&preview["fields"],V::Object(m) if !m.is_empty()),
            "refused",
        )?;
        let k = format!("create/{id}");
        let previous = self.db.get(&k)?;
        let intent = obj!("request"=>request,"device"=>device);
        let receipt = format!("created/{id}");
        let result = if previous != V::Null {
            require(previous == intent, "refused")?;
            let saved = self.db.get(&receipt)?;
            if saved != V::Null {
                return Ok(saved);
            }
            route.lookup(id)
        } else {
            require(preview == current, "superseded")?;
            route.verify(request)?;
            self.db.put(&k, &intent)?;
            route.send(request, None)
        }
        .map_err(|_| Error("unknown"))?;
        require(
            result["commandId"].s() == id && !result["itemId"].s().is_empty(),
            "unknown",
        )?;
        self.db.put(&receipt, &result)?;
        Ok(result)
    }
}

/// A form binds named answers to a particular rendering of a checked card.
impl Core {
    pub fn send_form(
        &mut self,
        peer: Peer,
        raw: &str,
        now: &str,
        route: &mut dyn Route,
    ) -> Result<V> {
        let m = parse(raw)?;
        let t = &m["target"];
        let k = &t["key"];
        let id = m["operationId"].s();
        let device = self.authorize(peer, "decide", k["source"].s(), now)?;
        require(
            m["version"].n() == 1 && !id.is_empty() && m["reviewed"].yes(),
            "refused",
        )?;
        if let Some(receipt) = self.repeated(id, raw, &device)? {
            return Ok(receipt);
        }
        let detail = self.detail(k, t["revision"].n(), now)?;
        let a = &detail["ask"];
        require(
            t["askId"] == a["id"]
                && t["expiresAt"] == a["expiresAt"]
                && detail.hash()? == m["offerHash"].s(),
            "superseded",
        )?;
        let questions = detail["render"]["questions"].list();
        let V::Object(answers) = &m["answers"] else {
            return Err(Error("refused"));
        };
        require(
            !questions.is_empty() && answers.len() == questions.len(),
            "refused",
        )?;
        for q in questions {
            let values = answers.get(q["name"].s()).ok_or(Error("refused"))?;
            let V::Array(values) = values else {
                return Err(Error("refused"));
            };
            require(
                values
                    .iter()
                    .all(|v| matches!(v,V::Text(s) if !s.contains('\0'))),
                "refused",
            )?;
            match q["kind"].s() {
                "text" => require(values.len() == 1, "refused")?,
                "checkbox" => {
                    let mut seen = std::collections::HashSet::new();
                    require(
                        values
                            .iter()
                            .all(|v| seen.insert(v.s()) && q["options"].list().contains(v)),
                        "refused",
                    )?;
                }
                _ => return Err(Error("refused")),
            }
        }
        let payload = obj!("choice"=>&m["action"],"fields"=>&m["answers"]);
        let op = obj!("version"=>1,"id"=>id,"action"=>"card act","target"=>k,"payload"=>&payload,
          "draftHash"=>m.hash()?,"state"=>"recorded","deliveryLevel"=>"recorded",
          "sourceContext"=>obj!("offer"=>&a["id"],"lifecycle"=>"open","options"=>&a["options"],"answers"=>payload,
          "reviewRevision"=>&a["revision"],"expiresAt"=>&a["expiresAt"],"canonicalHash"=>&m["offerHash"]));
        self.submit(
            &Submission {
                raw,
                purpose: "decide",
                peer,
                now,
                fail: "",
            },
            &op,
            route,
        )
    }
}

// Screen-side state. Recognition cannot release a message or confirm an action.
// The host schedules the timer and calls the regular owner submission methods.
#[derive(Default)]
pub enum PushToTalk {
    #[default]
    Idle,
    Message(V, std::time::Instant),
    Action(V),
}
impl PushToTalk {
    pub fn release_message(&mut self, draft: &V, now: std::time::Instant) -> Result<()> {
        require(
            matches!(self, Self::Idle)
                && !draft.has("choice")
                && !draft["text"].s().trim().is_empty(),
            "refused",
        )?;
        let saved = reviewed(draft)?;
        require(saved["hash"] == draft["hash"], "superseded")?;
        *self = Self::Message(draft.clone(), now + std::time::Duration::from_secs(3));
        Ok(())
    }
    pub fn undo(&mut self) {
        *self = Self::Idle;
    }
    pub fn due(&mut self, current: &V, now: std::time::Instant) -> Result<Option<V>> {
        let Self::Message(saved, end) = self else {
            return Ok(None);
        };
        if saved != current {
            self.undo();
            return Err(Error("superseded"));
        }
        if now < *end {
            return Ok(None);
        }
        self.undo();
        Ok(Some(reviewed(current)?))
    }
    pub fn release_action(&mut self, decision: &V) -> Result<()> {
        require(matches!(self, Self::Idle), "refused")?;
        check("decision-envelope", decision)?;
        *self = Self::Action(decision.clone());
        Ok(())
    }
    pub fn confirm(&mut self, shown: &V) -> Result<V> {
        let Self::Action(decision) = std::mem::take(self) else {
            return Err(Error("refused"));
        };
        require(&decision == shown, "superseded")?;
        Ok(decision)
    }
}
