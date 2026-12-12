use crate::{
    policy::Peer,
    store::{AFTER, LAUNCH, Mailbox},
    *,
};
pub const LEVELS: [&str; 4] = ["recorded", "rung", "picked up", "reply seen"];

/// The owner re-reads adapter facts before marking a launch. A read never sends.
pub trait Route {
    fn ceiling(&self) -> &str;
    fn verify(&self, op: &V) -> Result<()>;
    fn send(&mut self, op: &V, link: Option<&str>) -> Result<V>;
    fn lookup(&self, id: &str) -> Result<V>;
}
pub fn proof(level: &str, evidence: &str) -> V {
    obj!("version"=>1,"level"=>level,"evidence"=>evidence)
}
fn rank(level: &str) -> Result<usize> {
    LEVELS
        .iter()
        .position(|l| *l == level)
        .ok_or(Error("refused"))
}
fn operation_event(op: &V, id: &str, owner: &str, seq: i64, payload: V, kind: &str) -> V {
    let t = &op["target"];
    let mut e = obj!("version"=>1,"owner"=>owner,"ownerSequence"=>seq,"source"=>&t["source"],"account"=>&t["account"],
        "object"=>&t["object"],"id"=>id,"payload"=>payload,"kind"=>kind,"revision"=>op["sourceContext"]["reviewRevision"].n().max(0));
    if t.has("occurrence") {
        e = e.with("occurrence", &t["occurrence"]);
    }
    e
}
pub struct Submission<'a> {
    pub raw: &'a str,
    pub purpose: &'a str,
    pub peer: Peer<'a>,
    pub now: &'a str,
    pub fail: &'a str,
}
impl Core {
    pub fn receipt(&self, id: &str) -> Result<V> {
        let c = self.db.get(&format!("claim/{id}"))?;
        require(c != V::Null, "refused")?;
        let result = self.db.get(&format!("receipt/{id}"))?;
        if result != V::Null {
            return Ok(result);
        }
        if self.mailbox.path_exists(id)? && self.mailbox.read(id)?["launched"].yes() {
            return Err(Error("unknown"));
        }
        Ok(proof("recorded", "owner committed operation"))
    }
    pub(crate) fn repeated(&self, id: &str, raw: &str, device: &str) -> Result<Option<V>> {
        let c = self.db.get(&format!("claim/{id}"))?;
        if c == V::Null {
            return Ok(None);
        }
        require(c["raw"].s() == raw && c["device"].s() == device, "refused")?;
        self.receipt(id).map(Some)
    }
    pub fn decide(
        &mut self,
        peer: Peer,
        raw: &str,
        now: &str,
        route: &mut dyn Route,
        fail: &str,
    ) -> Result<V> {
        let d = parse(raw)?;
        check("decision-envelope", &d)?;
        let t = &d["target"];
        let k = &t["key"];
        let device = self.authorize(peer, "decide", k["source"].s(), now)?;
        require(device == d["caller"]["deviceId"].s(), "refused")?;
        let id = d["operationId"].s();
        if let Some(receipt) = self.repeated(id, raw, &device)? {
            return Ok(receipt);
        }
        let a = self.db.stored_ask(t["askId"].s())?;
        require(
            a["expiresAt"] == t["expiresAt"]
                && a["revision"] == t["revision"]
                && a["source"] == k["source"]
                && a["sessionId"] == k["object"],
            "superseded",
        )?;
        require(
            self.db.winner(t["askId"].s())? == V::Null,
            "already answered",
        )?;
        if self
            .log()?
            .iter()
            .any(|e| e["kind"].s() == "answered" && key(e) == *k && e["revision"] == t["revision"])
        {
            return Err(Error("already answered"));
        }
        let detail = self.detail(k, t["revision"].n(), now)?;
        require(detail["ask"]["id"] == t["askId"], "superseded")?;
        let answer = obj!("choice"=>&d["decision"]["choice"]);
        let action = if a["kind"].s() == "permission" {
            "approval decision"
        } else {
            "card act"
        };
        let op = obj!("version"=>1,"id"=>id,"action"=>action,"draftHash"=>d["decision"].hash()?,
            "target"=>k,"payload"=>&answer,"state"=>"recorded","deliveryLevel"=>"recorded",
            "sourceContext"=>obj!("offer"=>&a["id"],"lifecycle"=>"open","options"=>&a["options"],"answers"=>&answer,
                "reviewRevision"=>&a["revision"],"expiresAt"=>&a["expiresAt"],"canonicalHash"=>detail.hash()?));
        self.submit(
            &Submission {
                raw,
                purpose: "decide",
                peer,
                now,
                fail,
            },
            &op,
            route,
        )
    }
    pub(crate) fn submit(&mut self, s: &Submission, op: &V, route: &mut dyn Route) -> Result<V> {
        check("operation", op)?;
        let id = op["id"].s();
        let ctx = &op["sourceContext"];
        let ask = ctx["offer"].s();
        let source = op["target"]["source"].s();
        let device = self.authorize(s.peer, s.purpose, source, s.now)?;
        self.health(source)?;
        if let Some(receipt) = self.repeated(id, s.raw, &device)? {
            return Ok(receipt);
        }
        let tx = self.db.begin()?;
        let manifest = self.adapter(source, "sends")?;
        let ceiling = manifest["sendRoutes"].list()[0]["maxDeliveryLevel"].s();
        require(rank(route.ceiling())? <= rank(ceiling)?, "refused")?;
        if !ask.is_empty() {
            let card = self.db.get(&format!("card/{ask}"))?;
            if card != V::Null {
                require(
                    !crate::adapters::render(&card)["openInSource"].yes()
                        && (card["questions"].list().is_empty() || op["payload"].has("fields"))
                        && (!card["actionOnly"].yes() || op["action"].s() == "card act"),
                    "refused",
                )?;
            }
            require(self.db.winner(ask)? == V::Null, "already answered")?;
            let choice = if op["payload"].has("choice") {
                op["payload"]["choice"].s()
            } else {
                id
            };
            self.db.claim(ask, choice)?;
        }
        let state = obj!("op"=>op,"raw"=>s.raw,"device"=>&*device,"purpose"=>s.purpose);
        let e = operation_event(
            op,
            &format!("operation/{id}"),
            &self.owner,
            self.log()?.len() as i64 + 1,
            obj!("operationId"=>id,"draftHash"=>&op["draftHash"]),
            "operation",
        );
        check("event", &e)?;
        // A single owner serializes commands. The unique operation and sequence
        // constraints roll the whole transaction back on a competing insert.
        tx.execute(
            "INSERT INTO state VALUES(?,?)",
            [format!("claim/{id}"), state.to_string()],
        )?;
        self.db.insert(&e)?;
        tx.commit()?;
        require(s.fail != AFTER, "crash")?;
        self.mailbox.record(op, "")?;
        let ready = (|| {
            self.authorize(s.peer, s.purpose, source, s.now)?;
            self.health(source)?;
            if !ask.is_empty() {
                let detail = self.detail(&key(&op["target"]), ctx["reviewRevision"].n(), s.now)?;
                require(detail.hash()? == ctx["canonicalHash"].s(), "superseded")?;
            }
            rank(route.ceiling())?;
            route.verify(op)
        })();
        if let Err(err) = ready {
            self.db
                .put(&format!("receipt/{id}"), &obj!("state"=>err.0))?;
            return Err(err);
        }
        require(self.mailbox.launch(id)?, "unknown")?;
        let result = route.send(op, self.holds.get(ask).map(String::as_str));
        require(s.fail != LAUNCH, "crash")?;
        // A correlated terminal loss is stronger evidence than a transport timeout.
        if result == Err(Error("already answered")) {
            self.db
                .put(&format!("receipt/{id}"), &obj!("state"=>"already answered"))?;
            return Err(Error("already answered"));
        }
        let receipt = result.map_err(|_| Error("unknown"))?;
        self.observe(op, &receipt, route.ceiling())
    }
    fn observe(&self, op: &V, p: &V, ceiling: &str) -> Result<V> {
        check("delivery-level", p)?;
        let id = op["id"].s();
        let level = p["level"].s();
        require(rank(level)? <= rank(ceiling)?, "refused")?;
        let previous = self.db.get(&format!("receipt/{id}"))?;
        if previous != V::Null && rank(previous["level"].s())? >= rank(level)? {
            return Ok(previous);
        }
        self.mailbox.receipt(id, p)?;
        let e = operation_event(
            op,
            &format!("receipt/{id}/{level}"),
            &self.owner,
            self.log()?.len() as i64 + 1,
            obj!("operationId"=>id,"deliveryLevel"=>level,"proof"=>&p["evidence"]),
            "receipt",
        );
        check("event", &e)?;
        let tx = self.db.begin()?;
        self.db.insert(&e)?;
        self.db.put(&format!("receipt/{id}"), p)?;
        tx.commit()?;
        Ok(p.clone())
    }
    pub fn reconcile(&self, id: &str, route: &dyn Route) -> Result<V> {
        let c = self.db.get(&format!("claim/{id}"))?;
        require(c != V::Null, "refused")?;
        let op = &c["op"];
        self.mailbox.record(op, "")?;
        if !self.mailbox.read(id)?["launched"].yes() {
            return self.receipt(id);
        }
        match route.lookup(id) {
            Ok(p) => self.observe(op, &p, route.ceiling()),
            Err(_) => self.receipt(id),
        }
    }
}
