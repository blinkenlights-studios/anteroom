//! Hermes Webapp v1.0.0 and v1.0.2. The operator owns sign-in. Never log gateway data.
use super::*;
use crate::screens::{Feed, Turn, publish};
use anteroom_core::intake::valid_id;
use serde_json::{Value as Json, json};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use tungstenite::{
    Message, WebSocket,
    client::{IntoClientRequest, client_with_config},
    protocol::WebSocketConfig,
};

const SOURCE_ID: &str = "hermes";
const PROTOCOL: &str = "hermes-gateway-v1";
const WAIT: Duration = Duration::from_secs(5);
const LOST: Error = Error("stale");

const TICKET: &str = "/api/webapp/socket-ticket";
const PRIVATE: Error = Error("private cookie file required");

fn open_jar(path: &Path) -> Result<fs::File> {
    use rustix::fs::{Mode, OFlags, open};
    use std::os::unix::fs::MetadataExt;
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let file = fs::File::from(open(path, flags, Mode::empty()).map_err(|_| PRIVATE)?);
    let m = file.metadata().map_err(|_| PRIVATE)?;
    require(
        m.is_file() && m.uid() == rustix::process::getuid().as_raw() && m.mode() & 0o077 == 0,
        PRIVATE.0,
    )?;
    Ok(file)
}

// One request, one loopback host. Never combine cookies from distinct origins.
fn ticket_cookies(path: &Path) -> Result<(String, ureq::http::HeaderValue)> {
    let mut jar = String::new();
    open_jar(path)?
        .take(65537)
        .read_to_string(&mut jar)
        .map_err(|_| LOST)?;
    require(jar.len() <= 65536, "stale")?;
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let mut cookies = vec![];
    let mut host = None;
    for line in jar.lines() {
        let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = line.split('\t').collect();
        let &[domain, subdomains, scope, secure, expiry, name, value] = fields.as_slice() else {
            return Err(LOST);
        };
        let domain = domain.strip_prefix('.').unwrap_or(domain);
        if !(domain == Ipv4Addr::LOCALHOST.to_string() || domain == "localhost")
            || !matches!(subdomains, "TRUE" | "FALSE")
            || secure != "FALSE"
            || !scope.starts_with('/')
            || !TICKET.strip_prefix(scope).is_some_and(|rest| {
                rest.is_empty() || scope.ends_with('/') || rest.starts_with('/')
            })
            || !expiry.parse::<i64>().is_ok_and(|t| t == 0 || t > now)
        {
            continue;
        }
        require(
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
                && value.bytes().all(|b| b.is_ascii_graphic() && b != b';')
                && host.is_none_or(|h| h == domain),
            "stale",
        )?;
        host = Some(domain);
        cookies.push((scope.len(), name, value));
    }
    let host = host.ok_or(LOST)?.to_owned();
    cookies.sort_by_key(|c| std::cmp::Reverse(c.0));
    let mut header = String::new();
    for (_, name, value) in cookies {
        if !header.is_empty() {
            header.push_str("; ");
        }
        header.push_str(name);
        header.push('=');
        header.push_str(value);
    }
    let mut value = ureq::http::HeaderValue::from_str(&header).map_err(|_| LOST)?;
    value.set_sensitive(true);
    Ok((host, value))
}

struct Gateway {
    socket: WebSocket<TcpStream>,
    next: i64,
    // The last failed turn's error layer and code per session, never its text.
    errors: BTreeMap<String, String>,
}
// A failed turn closes with `message.complete`, `status: "error"` and an
// advisory `error_surface` (tui_gateway/session_auto_continue.py:581-586).
fn turn_error(e: &Json) -> Option<(String, String)> {
    let p = &e["payload"];
    if e["type"] != "message.complete" || p["status"] != "error" {
        return None;
    }
    let sid = e["session_id"].as_str().filter(|s| valid_id(s))?;
    let word = |k: &str| {
        p["error_surface"][k].as_str().filter(|v| {
            (1..=40).contains(&v.len())
                && v.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-.".contains(&b))
        })
    };
    let text = match (word("layer"), word("code")) {
        (Some(layer), Some(code)) => format!("{layer}/{code}"),
        _ => "error".into(),
    };
    Some((sid.to_owned(), text))
}
impl Gateway {
    fn connect(port: u16, jar: Option<&Path>) -> Result<Self> {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(WAIT))
            .build()
            .into();
        let mut authority = addr.to_string();
        let mut post = agent.post(format!("http://{addr}{TICKET}?socket=gateway"));
        if let Some(path) = jar {
            let (host, cookies) = ticket_cookies(path)?;
            authority = format!("{host}:{port}");
            post = post.header("host", &authority).header("cookie", cookies);
        }
        let mut response = post.send_empty().map_err(|_| LOST)?;
        require(response.status().is_success(), "stale")?;
        let body = response
            .body_mut()
            .with_config()
            .limit(8192)
            .read_to_string()
            .map_err(|_| LOST)?;
        let ticket: Json = serde_json::from_str(&body).map_err(|_| LOST)?;
        let ticket = ticket["ticket"].as_str().ok_or(LOST)?;
        require(
            !ticket.is_empty()
                && ticket
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)),
            "stale",
        )?;
        let mut request = format!("ws://{authority}/api/ws")
            .into_client_request()
            .map_err(|_| LOST)?;
        request.headers_mut().insert(
            "sec-websocket-protocol",
            format!("{PROTOCOL}, hermes-gateway-ticket.{ticket}")
                .parse()
                .map_err(|_| LOST)?,
        );
        let stream = TcpStream::connect_timeout(&addr, WAIT)?;
        stream.set_read_timeout(Some(WAIT))?;
        stream.set_write_timeout(Some(WAIT))?;
        let config = WebSocketConfig::default()
            .max_message_size(Some(8 * LIMIT))
            .max_frame_size(Some(8 * LIMIT));
        let (socket, reply) =
            client_with_config(request, stream, Some(config)).map_err(|_| LOST)?;
        require(
            reply
                .headers()
                .get("sec-websocket-protocol")
                .is_some_and(|v| v == PROTOCOL),
            "stale",
        )?;
        Ok(Self {
            socket,
            next: 0,
            errors: BTreeMap::new(),
        })
    }
    fn note(&mut self, event: &Json) {
        if let Some((sid, text)) = turn_error(event) {
            if self.errors.len() < 64 || self.errors.contains_key(&sid) {
                self.errors.insert(sid, text);
            }
        } else if event["type"] == "message.complete"
            && let Some(sid) = event["session_id"].as_str()
        {
            self.errors.remove(sid);
        }
    }
    fn rpc(&mut self, method: &str, params: Json, events: &mut Vec<Json>) -> Result<Json> {
        self.next += 1;
        let request = json!({"jsonrpc":"2.0","id":self.next,"method":method,"params":params});
        self.socket
            .send(Message::text(request.to_string()))
            .map_err(|_| LOST)?;
        let start = Instant::now();
        let mut event_bytes = 0;
        loop {
            require(start.elapsed() < WAIT, "stale")?;
            let data = match self.socket.read().map_err(|_| LOST)? {
                Message::Text(text) => text,
                Message::Ping(_) | Message::Pong(_) => continue,
                _ => return Err(LOST),
            };
            let frame: Json = serde_json::from_str(&data).map_err(|_| LOST)?;
            require(frame["jsonrpc"] == "2.0", "stale")?;
            if frame["method"] == "event" {
                let event = &frame["params"];
                self.note(event);
                if matches!(
                    event["type"].as_str(),
                    Some("approval.request" | "approval.settled")
                ) {
                    event_bytes += data.len();
                    require(
                        events.len() < 512 && event_bytes <= 8 * LIMIT && data.len() <= LIMIT,
                        "stale",
                    )?;
                    events.push(event.clone());
                }
                continue;
            }
            if frame.get("method").is_some() {
                continue;
            }
            // The gateway answered and refused. The connection stays usable.
            if frame["id"] == self.next && frame.get("error").is_some() {
                return Err(Error("refused"));
            }
            require(
                frame["id"] == self.next && frame["result"].is_object(),
                "stale",
            )?;
            return Ok(frame["result"].clone());
        }
    }
    // Drain buffered notifications even when no screen is connected. A wake
    // triggers a complete read on the subscription, including replay gaps.
    fn changed(&mut self) -> Result<bool> {
        self.socket.get_mut().set_nonblocking(true)?;
        let result = self.drain();
        self.socket.get_mut().set_nonblocking(false)?;
        result
    }
    fn drain(&mut self) -> Result<bool> {
        let mut changed = false;
        for _ in 0..256 {
            match self.socket.read() {
                Ok(Message::Text(t)) => {
                    let v: Json = serde_json::from_str(&t).map_err(|_| LOST)?;
                    if v["method"] == "event" {
                        self.note(&v["params"]);
                    }
                    if v["method"] == "event"
                        && matches!(
                            v["params"]["type"].as_str(),
                            Some("approval.request" | "approval.settled" | "session.replay_gap")
                        )
                    {
                        changed = true;
                    }
                }
                Ok(Message::Ping(_) | Message::Pong(_)) => {}
                Err(tungstenite::Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    break;
                }
                _ => return Err(LOST),
            }
        }
        Ok(changed)
    }
    fn read_pending(&mut self, saved: &V, watermarks: &mut V) -> Result<BTreeMap<String, V>> {
        let reconnect = self.next == 0;
        let mut events = vec![];
        let list = self.rpc("session.active_list", json!({}), &mut events)?;
        let mut pending = BTreeMap::new();
        let start = Instant::now();
        for row in list["sessions"].as_array().ok_or(LOST)? {
            let sid = row["id"].as_str().ok_or(LOST)?;
            require(
                valid_id(sid)
                    && start.elapsed() < Duration::from_secs(15)
                    && !pending.contains_key(sid),
                "stale",
            )?;
            if reconnect && saved.has(sid) {
                self.rpc("session.events.since",json!({"session_id":sid,"last_sequence":saved[sid]["seq"].n(),"replay_epoch":saved[sid]["epoch"].s()}),&mut events)?;
            }
            let snap = self.rpc(
                "session.resume",
                json!({"session_id":sid,"omit_messages":true}),
                &mut events,
            )?;
            require(
                snap["session_id"] == sid
                    && snap["replay_epoch"].as_str().is_some_and(|s| !s.is_empty()),
                "stale",
            )?;
            let generation = snap["execution_generation"].as_i64().ok_or(LOST)?;
            let mut prompts = BTreeMap::new();
            for p in snap["prompts"].as_array().ok_or(LOST)? {
                if p["kind"] == "approval" {
                    let id = p["prompt_id"].as_str().ok_or(LOST)?;
                    require(
                        p["execution_generation"] == generation
                            && prompts.insert(id.to_owned(), p.clone()).is_none(),
                        "stale",
                    )?;
                }
            }
            pending.insert(
                sid.to_owned(),
                (
                    generation,
                    snap["replay_epoch"].clone(),
                    snap["last_sequence"].as_i64().ok_or(LOST)?,
                    prompts,
                ),
            );
        }
        // A notification can overtake its resume reply. The snapshot already covers
        // notifications through last_sequence for its own replay epoch.
        for e in events {
            let sid = e["session_id"].as_str().ok_or(LOST)?;
            let Some((generation, epoch, seq, prompts)) = pending.get_mut(sid) else {
                continue;
            };
            let p = &e["payload"];
            let n = e["seq"].as_i64().ok_or(LOST)?;
            require(e["replay_epoch"] == *epoch, "stale")?;
            if n <= *seq || p["execution_generation"] != *generation {
                continue;
            }
            *seq = n;
            let id = p["prompt_id"].as_str().ok_or(LOST)?;
            if e["type"] == "approval.settled" {
                prompts.remove(id);
            } else {
                prompts.insert(id.to_owned(), p.clone());
            }
        }
        let mut offers = BTreeMap::new();
        for (sid, (_, epoch, seq, prompts)) in pending {
            require((0..=9007199254740991).contains(&seq), "stale")?;
            *watermarks = std::mem::take(watermarks)
                .with(&sid, obj!("epoch"=>epoch.as_str().ok_or(LOST)?,"seq"=>seq));
            for (id, p) in prompts {
                require(valid_id(&id) && p["kind"] == "approval", "stale")?;
                let cmd = p["command"].as_str().ok_or(LOST)?;
                let title = p["description"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Review command");
                let generation = p["execution_generation"].as_i64().ok_or(LOST)?;
                require(
                    (0..=9007199254740991).contains(&generation) && !cmd.is_empty(),
                    "stale",
                )?;
                let choices = p["choices"].as_array().ok_or(LOST)?;
                let mut options = vec![];
                for (action, label) in [("once", "Allow once"), ("deny", "Deny")] {
                    if choices.iter().any(|v| v == action) {
                        options.push(obj!("id"=>action,"label"=>label));
                    }
                }
                let binding = obj!("session"=>&*sid,"prompt"=>&*id,"generation"=>generation);
                let occurrence = format!("hermes-{}", binding.hash()?);
                let seconds = match p.get("timeout_s") {
                    None | Some(Json::Null) => 86400,
                    Some(v) => v.as_f64().filter(|t| *t >= 0.0).ok_or(LOST)?.min(86400.0) as i64,
                };
                let ask = obj!("version"=>1,"id"=>&*occurrence,"source"=>SOURCE_ID,"owner"=>"desktop","sessionId"=>&*sid,
 "revision"=>generation,"returnPath"=>id,"kind"=>"permission","title"=>title,"detail"=>cmd,"options"=>options);
                let card = obj!("ask"=>&ask,"occurrence"=>&*occurrence,"kind"=>"approval","checked"=>true,"subscribed"=>true,"complete"=>p.get("edit").is_none() && !ask["options"].list().is_empty(),"timeout"=>seconds);
                offers.insert(occurrence, card);
            }
        }
        Ok(offers)
    }
}
pub struct Hermes {
    jar: Option<PathBuf>,
    port: u16,
    refresh: Instant,
    prepared: Option<(String, bool)>,
    admission: Option<(String, Json)>,
    gateway: Option<Gateway>,
    offers: BTreeMap<String, V>,
}
impl Hermes {
    pub fn new(port: u16) -> Self {
        Self {
            jar: None,
            port,
            refresh: Instant::now(),
            prepared: None,
            admission: None,
            gateway: None,
            offers: BTreeMap::new(),
        }
    }
    pub(crate) fn sessions(&mut self) -> Result<Vec<V>> {
        let mut gateway = Gateway::connect(self.port, self.jar.as_deref())?;
        let list = gateway.rpc("session.active_list", json!({}), &mut vec![])?;
        self.gateway = Some(gateway);
        let mut ids = std::collections::HashSet::new();
        list["sessions"]
            .as_array()
            .ok_or(LOST)?
            .iter()
            .map(|row| {
                let id = row["id"].as_str().ok_or(LOST)?;
                require(valid_id(id) && ids.insert(id), "stale")?;
                Ok(obj!("id"=>id,"title"=>row["title"].as_str().unwrap_or_default()))
            })
            .collect()
    }
    pub fn with_jar(mut self, path: PathBuf) -> Result<Self> {
        open_jar(&path)?;
        self.jar = Some(path);
        Ok(self)
    }
}
impl Feed for Hermes {
    fn name(&self) -> &'static str {
        SOURCE_ID
    }
    fn poll(&mut self, c: &mut Core) -> Result<()> {
        self.refresh = Instant::now() + Duration::from_secs(2);
        let old = c.db.get("reader/hermes")?;
        if old == V::Null {
            c.start_reader(SOURCE_ID, 0)?;
        }
        let mut gateway = match self.gateway.take() {
            Some(g) => g,
            None => Gateway::connect(self.port, self.jar.as_deref())?,
        };
        let mut watermarks = V::object();
        let mut offers = gateway.read_pending(&c.db.get("hermes-watermarks")?, &mut watermarks)?;
        for (id, card) in &mut offers {
            // Re-reading the same prompt must never extend its local review window.
            let deadline = if let Some(prev) = old["cards"]
                .list()
                .iter()
                .find(|p| p["occurrence"].s() == id)
            {
                prev["ask"]["expiresAt"].clone()
            } else {
                let end = OffsetDateTime::now_utc() + time::Duration::seconds(card["timeout"].n());
                V::from(end.format(&Rfc3339).map_err(|_| LOST)?)
            };
            *card = card
                .clone()
                .with("ask", card["ask"].clone().with("expiresAt", deadline));
        }
        publish(c, SOURCE_ID, offers.values().cloned().collect())?;
        c.db.put("hermes-watermarks", &watermarks)?;
        self.refresh = Instant::now() + Duration::from_secs(15);
        self.offers = offers;
        self.gateway = Some(gateway);
        Ok(())
    }
    fn tick(&mut self, c: &mut Core) -> Result<()> {
        if let Some(g) = self.gateway.as_mut() {
            match g.changed() {
                Ok(true) => return self.poll(c),
                Ok(false) => {}
                Err(e) => {
                    self.gateway = None;
                    self.refresh = Instant::now() + Duration::from_secs(1);
                    return Err(e);
                }
            }
        }
        if Instant::now() >= self.refresh {
            self.poll(c)?;
        }
        Ok(())
    }
    fn prepare(&mut self, r: &V) -> Result<()> {
        self.prepared = None;
        self.admission = None;
        let sid = r["session"].s();
        require(r["route"].s() == "hermes" && valid_id(sid), "refused")?;
        let mut gateway = match self.gateway.take() {
            Some(g) => g,
            None => Gateway::connect(self.port, self.jar.as_deref())?,
        };
        self.refresh = Instant::now();
        let snap = gateway.rpc(
            "session.resume",
            json!({"session_id":sid,"omit_messages":true}),
            &mut vec![],
        )?;
        self.gateway = Some(gateway);
        require(
            snap["session_id"] == sid
                && snap["subscription_id"].as_str().is_some_and(valid_id)
                && snap["queue_held"] == false,
            "refused",
        )?;
        self.prepared = Some((sid.to_string(), snap["running"].as_bool().ok_or(LOST)?));
        Ok(())
    }
    fn ring(&mut self, r: &V, id: &str, text: &str) -> Result<&'static str> {
        let (sid, busy) = self.prepared.take().ok_or(LOST)?;
        require(sid == r["session"].s(), "refused")?;
        let mut gateway = self.gateway.take().ok_or(LOST)?;
        let params = json!({"session_id":sid,"submission_id":format!("anteroom-{id}"),"queued":busy,"text":text});
        let receipt = gateway.rpc("prompt.submit", params, &mut vec![])?;
        // An earlier turn's error on this session is not this message's evidence.
        gateway.errors.remove(&sid);
        self.gateway = Some(gateway);
        require(
            receipt["ref"]["session_id"] == sid
                && receipt["admission_id"].as_str().is_some_and(valid_id),
            "unknown",
        )?;
        let state = match receipt["status"].as_str() {
            Some("queued") => "queued",
            Some("started" | "terminal") => "rung",
            _ => return Err(Error("unknown")),
        };
        self.admission = Some((id.to_owned(), receipt));
        Ok(state)
    }
    fn agent_receipt(&mut self, id: &str) -> Result<V> {
        let (sent, accepted) = self.admission.take().ok_or(LOST)?;
        let sid = accepted["ref"]["session_id"].as_str().ok_or(LOST)?;
        let admission = accepted["admission_id"].as_str().ok_or(LOST)?;
        require(
            sent == id && accepted["ref"]["profile_id"].as_str().is_some_and(valid_id),
            "unknown",
        )?;
        let gateway = self.gateway.as_mut().ok_or(LOST)?;
        let params = json!({"session_id":sid, "admission_id":admission});
        let start = Instant::now();
        loop {
            let r = gateway.rpc("prompt.receipt", params.clone(), &mut vec![])?;
            require(
                r["ref"] == accepted["ref"] && r["admission_id"] == admission,
                "unknown",
            )?;
            let status = r["status"].as_str().ok_or(LOST)?;
            if status == "queued" && start.elapsed() < Duration::from_secs(15) {
                thread::sleep(Duration::from_millis(500));
                continue;
            }
            let receipt = match status {
                "started" => proof("picked up", "Hermes started the turn"),
                "terminal" if r["outcome"] == "completed" => {
                    proof("picked up", "Hermes completed the turn")
                }
                "queued" => proof("rung", "Hermes queued the turn"),
                _ => return Err(Error("unknown")),
            };
            return Ok(obj!("admissionId"=>admission,"hermesStatus"=>status,"receipt"=>receipt));
        }
    }
    fn admitted(&self, id: &str) -> V {
        match &self.admission {
            Some((sent, r)) if sent == id => {
                obj!("session"=>r["ref"]["session_id"].as_str().unwrap_or_default(),
                     "admission"=>r["admission_id"].as_str().unwrap_or_default())
            }
            _ => V::Null,
        }
    }
    // The admission ledger settles a turn whose result carries an error as
    // `failed` (gateway/session_results.py:62-74). prompt.receipt reports
    // status and outcome without the transcript (tui_gateway/contracts/canonical.py:33-60).
    fn settle(&mut self, turn: &V) -> Result<Turn> {
        let (sid, admission) = (turn["session"].s(), turn["admission"].s());
        require(valid_id(sid) && valid_id(admission), "refused")?;
        let mut gateway = match self.gateway.take() {
            Some(g) => g,
            None => Gateway::connect(self.port, self.jar.as_deref())?,
        };
        let params = json!({"session_id":sid,"admission_id":admission});
        let r = match gateway.rpc("prompt.receipt", params, &mut vec![]) {
            Ok(r) => r,
            // An unreadable admission gives no evidence either way. Stop following it.
            Err(Error("refused")) => {
                self.gateway = Some(gateway);
                return Ok(Turn::Done);
            }
            Err(e) => return Err(e),
        };
        let error = gateway.errors.get(sid).cloned();
        self.gateway = Some(gateway);
        require(
            r["admission_id"] == admission && r["ref"]["session_id"] == sid,
            "unknown",
        )?;
        Ok(match (r["status"].as_str(), r["outcome"].as_str()) {
            (Some("terminal"), Some(o @ ("failed" | "rejected" | "cancelled" | "interrupted"))) => {
                Turn::Failed(match error {
                    Some(e) => format!("Hermes turn {o} ({e})"),
                    None => format!("Hermes turn {o}"),
                })
            }
            (Some("terminal"), _) => Turn::Done,
            _ => Turn::Pending,
        })
    }
    fn before_decision(&mut self, core: &mut Core) -> Result<()> {
        self.poll(core)
    }
}
impl Route for Hermes {
    fn ceiling(&self) -> &str {
        "picked up"
    }
    fn verify(&self, op: &V) -> Result<()> {
        let card = self
            .offers
            .get(op["target"]["occurrence"].s())
            .ok_or(LOST)?;
        let a = &card["ask"];
        require(
            self.gateway.is_some()
                && card["complete"].yes()
                && op["action"].s() == "approval decision"
                && op["target"]["object"] == a["sessionId"]
                && op["sourceContext"]["offer"] == a["id"]
                && op["sourceContext"]["reviewRevision"] == a["revision"]
                && matches!(op["payload"]["choice"].s(), "once" | "deny"),
            "refused",
        )
    }
    fn send(&mut self, op: &V, _: Option<&str>) -> Result<V> {
        self.verify(op)?;
        let ask = &self.offers[op["target"]["occurrence"].s()]["ask"];
        let params = json!({"session_id":ask["sessionId"].s(),"execution_generation":ask["revision"].n(),
 "prompt_id":ask["returnPath"].s(),"choice":op["payload"]["choice"].s()});
        let mut gateway = self.gateway.take().ok_or(LOST)?;
        self.refresh = Instant::now();
        let reply = gateway.rpc("approval.respond", params, &mut vec![])?;
        require(reply["prompt_id"] == ask["returnPath"].s(), "unknown")?;
        self.gateway = Some(gateway);
        match reply["status"].as_str() {
            Some("resolved") => Ok(proof("picked up", "gateway resolved this prompt")),
            Some("already_resolved") => Err(Error("already answered")),
            _ => Err(Error("unknown")),
        }
    }
    fn lookup(&self, _: &str) -> Result<V> {
        Err(Error("unknown"))
    }
}
