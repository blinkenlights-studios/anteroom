//! Local prototype. The operator trusts the OS account sharing the private directory.
use super::*;
use std::{
    os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt},
    sync::{Arc, Mutex},
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub const SCREEN: &str = "local-screen";
pub(crate) fn now() -> Result<String> {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|_| Error("clock failure"))
}
pub enum Turn {
    Pending,
    Done,
    Failed(String),
}
pub trait Feed: Route + Send {
    fn name(&self) -> &'static str;
    fn poll(&mut self, core: &mut Core) -> Result<()>;
    fn tick(&mut self, _: &mut Core) -> Result<()> {
        Ok(())
    }
    fn prepare(&mut self, _: &V) -> Result<()> {
        Err(Error("refused"))
    }
    fn ring(&mut self, _: &V, _: &str, _: &str) -> Result<&'static str> {
        Err(Error("refused"))
    }
    fn agent_receipt(&mut self, _: &str) -> Result<V> {
        Err(Error("unknown"))
    }
    /// The host turn admitted by the last ring for this message, or null.
    fn admitted(&self, _: &str) -> V {
        V::Null
    }
    /// Read an admitted turn's state. Never resends.
    fn settle(&mut self, _: &V) -> Result<Turn> {
        Ok(Turn::Pending)
    }
    fn before_decision(&mut self, _: &mut Core) -> Result<()> {
        Ok(())
    }
}
pub(crate) fn publish(c: &mut Core, name: &str, cards: Vec<V>) -> Result<()> {
    let old = c.db.get(&format!("reader/{name}"))?;
    if old == V::Null {
        c.start_reader(name, 0)?;
    }
    let cursor = old["cursor"].n().max(0) + i64::from(old["cards"].list() != cards);
    c.refresh(
        name,
        &obj!("version"=>1,"complete"=>true,"cursor"=>cursor,"cards"=>cards),
    )
}
struct Sample;
impl Feed for Sample {
    fn name(&self) -> &'static str {
        "sample"
    }
    fn poll(&mut self, c: &mut Core) -> Result<()> {
        let mut cards = vec![];
        for id in ["colour", "message", "survey"] {
            let mut ask = example("ask")?
                .with("id", id)
                .with("sessionId", id)
                .with("source", self.name())
                .with("owner", &*c.owner);
            if id == "message" {
                ask = ask.with("title", "Write a note").with("options", vec![]);
            }
            let mut card = obj!("ask"=>ask,"kind"=>"question","occurrence"=>id,"checked"=>true,"lookup"=>true,"complete"=>true);
            if id == "survey" {
                card=card.with("questions",vec![obj!("name"=>"tags","kind"=>"checkbox","options"=>vec!["blue".into(),"green".into()])]);
            }
            cards.push(card);
        }
        publish(c, self.name(), cards)
    }
}
impl Route for Sample {
    fn ceiling(&self) -> &str {
        "picked up"
    }
    fn verify(&self, _: &V) -> Result<()> {
        Ok(())
    }
    fn send(&mut self, op: &V, _: Option<&str>) -> Result<V> {
        Ok(proof("picked up", op["id"].s()))
    }
    fn lookup(&self, _: &str) -> Result<V> {
        Err(Error("unknown"))
    }
}

struct Screens {
    ready: bool,
    actions: bool,
    messages: Option<crate::axi::Messages>,
    read_only: bool,
    broker: Option<crate::broker::Broker>,
    core: Core,
    feeds: BTreeMap<&'static str, Box<dyn Feed>>,
}
impl Screens {
    fn open(dir: &Path, feeds: Vec<Box<dyn Feed>>) -> Result<Self> {
        let c = Core::open(dir, "desktop")?;
        crate::broker::Broker::retire(dir)?;
        let mut sources = BTreeMap::new();
        require(!feeds.is_empty(), "missing adapter")?;
        for feed in feeds {
            let source = feed.name();
            require(sources.insert(source, feed).is_none(), "duplicate adapter")?;
        }
        let names = V::Array(sources.keys().map(|s| V::from(*s)).collect());
        let old = c.db.get("desktop-feeds")?;
        require(
            old == V::Null || old == names,
            "use a separate directory for different sources",
        )?;
        c.register(
            Peer::Admin,
            &example("device")?
                .with("id", SCREEN)
                .with("mode", "control"),
        )?;
        for &name in sources.keys() {
            let template = example("source")?;
            let endpoint = template["endpoint"]
                .clone()
                .with("deviceId", SCREEN)
                .with("serviceInstanceId", name);
            c.enroll(
                name,
                &template
                    .with("adapter", name)
                    .with("owner", &*c.owner)
                    .with("endpoint", endpoint)
                    .with("runMode", "local"),
            )?;
            c.register_adapter(Peer::Admin,&example("adapter")?.with("source",name).with("runMode","local").with("sendRoutes",
 vec![obj!("preconditions"=>vec!["reviewed".into()],"maxDeliveryLevel"=>"picked up")]))?;
            if old == V::Null {
                for purpose in ["read", "reply", "decide"] {
                    c.grant(
                        Peer::Admin,
                        SCREEN,
                        purpose,
                        &example("grant-and-policy")?
                            .with("target", name)
                            .with("destination", &*c.owner)
                            .with("action", if purpose == "read" { "read" } else { "change" }),
                    )?;
                }
            }
        }
        if old == V::Null {
            c.breaker(Peer::Admin, false)?;
            c.db.put("desktop-feeds", &names)?;
        }
        Ok(Self {
            ready: false,
            actions: false,
            messages: None,
            read_only: false,
            broker: None,
            core: c,
            feeds: sources,
        })
    }
    fn handle(&mut self, channel: &str, msg: &V) -> Result<V> {
        require(self.ready, "starting")?;
        let c = &mut self.core;
        if channel == "agent" {
            return self
                .broker
                .as_ref()
                .ok_or(Error("refused"))?
                .handle(c, &mut self.feeds, msg);
        }
        if let Some(messages) = &mut self.messages {
            messages.collect(c)?;
        }
        let now = now()?;
        let op = msg["op"].s();
        if op == "ready" && matches!(channel, "read" | "decision") {
            return Ok(
                obj!("pid"=>i64::from(std::process::id()),"actions"=>self.actions && !self.read_only),
            );
        }
        if channel == "read" {
            for &name in self.feeds.keys() {
                c.authorize(Peer::Reader(SCREEN), "read", name, &now)?;
            }
            return match op {
                "roster" | "thread" => {
                    let roster = &self.broker.as_ref().ok_or(Error("refused"))?.roster;
                    if op == "roster" {
                        Ok(roster.screen_roster().with("readOnly", self.read_only))
                    } else {
                        c.screen_thread(roster, msg["goalId"].s())
                    }
                }
                "snapshot" | "refresh" => {
                    if op == "refresh" {
                        require(matches!(msg["cursor"], V::Object(_)), "refused")?;
                    }
                    c.snapshot(&crate::screens::now()?)
                }
                "messages" if self.feeds.contains_key("infinitary") => {
                    crate::axi::messages::history(c, self.messages.as_ref())
                }
                "journal" => {
                    let mut entries = Vec::new();
                    for event in c
                        .log()?
                        .iter()
                        .rev()
                        .filter(|e| e["kind"].s() == "operation")
                        .take(50)
                    {
                        let id = event["payload"]["operationId"].s();
                        let claim = c.db.get(&format!("claim/{id}"))?;
                        let op = &claim["op"];
                        if claim["device"].s() == SCREEN {
                            let receipt =
                                c.receipt(id).unwrap_or_else(|_| obj!("state"=>"unknown"));
                            entries.push(obj!("id"=>id, "action"=>&op["action"],"source"=>&event["source"],
                                "object"=>&event["object"], "text"=>if op["payload"].has("choice") {&op["payload"]["choice"]} else {&op["payload"]["text"]},
                                "receipt"=>receipt));
                        }
                    }
                    Ok(entries.into())
                }
                "work" if self.feeds.contains_key("infinitary") => crate::axi::work::screen(c),
                "watch" if self.feeds.contains_key("infinitary") => {
                    let mut stats = c.db.get("axi-watch")?.without("cursor");
                    if stats == V::Null {
                        stats = obj!("mode"=>"unavailable");
                    }
                    Ok(stats.with(
                        "freshness",
                        c.health("infinitary")
                            .map(|_| "fresh")
                            .unwrap_or_else(|e| e.0),
                    ))
                }
                "sources" => {
                    let mut states = V::object();
                    for &name in self.feeds.keys() {
                        let state = if c.db.get(&format!("reader/{name}"))? == V::Null {
                            "unread"
                        } else {
                            c.health(name).map(|_| "fresh").unwrap_or_else(|e| e.0)
                        };
                        states = states.with(name, state);
                    }
                    Ok(states)
                }
                "detail" => {
                    let detail = c.detail(&msg["key"], msg["revision"].n(), &now)?;
                    if detail.has("note") {
                        return Ok(detail);
                    }
                    let hash = detail.hash()?;
                    let claimed = c.db.winner(detail["ask"]["id"].s())? != V::Null;
                    Ok(detail.with("offerHash", hash).with("claimed", claimed))
                }
                "receipt" => {
                    let id = msg["id"].s();
                    if id.starts_with("msg-") && c.db.get(&format!("message/{id}"))? != V::Null {
                        return crate::axi::messages::receipt(c, id, self.messages.as_ref());
                    }
                    match c.receipt(id) {
                        Err(Error("unknown")) => {
                            let claim = c.db.get(&format!("claim/{id}"))?;
                            let source = claim["op"]["target"]["source"].s();
                            let route = self.feeds.get(source).ok_or(Error("unknown"))?;
                            c.reconcile(id, route.as_ref())
                        }
                        result => result,
                    }
                }
                _ => Err(Error("refused")),
            };
        }
        require(!self.read_only && channel == "decision", "refused")?;
        let body = msg["body"].s();
        let request = parse(body)?;
        if op == "message" {
            return self
                .messages
                .as_mut()
                .ok_or(Error("refused"))?
                .send(c, body, &request, &now);
        }
        require(!request["operationId"].s().starts_with("msg-"), "refused")?;
        let source = match op {
            "decide" | "form" => request["target"]["key"]["source"].s(),
            "reply" => request["draft"]["recipient"].s(),
            _ => return Err(Error("refused")),
        };
        let route = self.feeds.get_mut(source).ok_or(Error("refused"))?.as_mut();
        if route.before_decision(c).is_err() {
            c.reader_lost(source)?;
        }
        let now = crate::screens::now()?;
        let peer = Peer::Screen(SCREEN);
        let response = match op {
            "decide" => c.decide(peer, body, &now, route, ""),
            "form" => c.send_form(peer, body, &now, route),
            "reply" => c.send_draft(peer, body, &now, route),
            _ => Err(Error("refused")),
        };
        if route.tick(c).is_err() {
            c.reader_lost(source)?;
        }
        response
    }
}

pub fn private(dir: &Path) -> Result<()> {
    let metadata = dir.symlink_metadata()?;
    require(
        metadata.is_dir()
            && metadata.uid() == rustix::process::getuid().as_raw()
            && metadata.mode() & 0o077 == 0,
        "private directory required",
    )
}
fn bind(dir: &Path, role: &str) -> Result<UnixListener> {
    let path = dir.join(format!("{role}.sock"));
    // The exclusive owner lock is held. Only replace sockets left by a dead owner.
    if let Ok(m) = path.symlink_metadata() {
        require(m.file_type().is_socket(), "refused")?;
        fs::remove_file(&path)?;
    }
    let listener = UnixListener::bind(&path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    Ok(listener)
}
fn accept(server: Arc<Mutex<Screens>>, listener: UnixListener, role: &'static str) -> Result<()> {
    let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    use std::sync::atomic::Ordering::Relaxed;
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        if active.load(Relaxed) >= 32 {
            continue;
        }
        let count = active.clone();
        let server = server.clone();
        count.fetch_add(1, Relaxed);
        thread::spawn(move || {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
            let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
            while let Ok(request) = read_frame(&stream) {
                let result = server
                    .lock()
                    .map_err(|_| Error("owner offline"))
                    .and_then(|mut s| s.handle(role, &request));
                let response = match result {
                    Ok(v) => obj!("ok"=>v),
                    Err(e) => obj!("error"=>e.0),
                };
                if write_frame(&stream, &response).is_err() || role == "agent" {
                    break;
                }
            }
            count.fetch_sub(1, Relaxed);
        });
    }
    Err(Error("owner offline"))
}
// This invocation has no listeners or retries and never loads an operator roster.
fn hermes_test(
    dir: &Path,
    mut feed: crate::hermes::Hermes,
    target: Option<&str>,
    enabled: bool,
) -> Result<()> {
    require(target.is_none() || enabled, "expected --allow-sends")?;
    let sessions = feed.sessions()?;
    let Some(sid) = target else {
        println!("{}", V::Array(sessions));
        return Ok(());
    };
    require(
        sessions.iter().any(|s| s["id"].s() == sid),
        "session is not active",
    )?;

    // Exclusive scratch owner. No existing work can enter this dispatch.
    let scratch = dir.join("hermes-test");
    fs::DirBuilder::new().mode(0o700).create(&scratch)?;
    let mut state = Screens::open(&scratch, vec![Box::new(feed)])?;
    let core = &state.core;
    let until = (OffsetDateTime::now_utc() + time::Duration::minutes(5))
        .format(&Rfc3339)
        .map_err(|_| Error("clock failure"))?;
    let goal =
        obj!("members"=>vec!["hermes".into()],"until"=>&*until,"maxMessages"=>1,"maxTurns"=>1);
    let agents = obj!("test-agent"=>V::object(),"hermes"=>obj!("route"=>"hermes","session"=>sid));
    let roster = core.roster(
        Peer::Admin,
        &obj!("version"=>1,"chief"=>"test-agent",
        "agents"=>agents,"goals"=>obj!("ping"=>goal)),
    )?;
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| Error("id failure"))?;
    let id = format!("test-{:032x}", u128::from_be_bytes(bytes));
    let message = obj!("version"=>1,"from"=>"test-agent","to"=>obj!("agent"=>"hermes"),
        "id"=>&*id,"goalId"=>"ping","expiresAt"=>until,"kind"=>"request","urgency"=>"normal",
        "body"=>"Anteroom delivery check. Please acknowledge briefly without using tools.");
    core.post(&roster, "test-agent", &message, &now()?)?;
    crate::broker::dispatch(core, &roster, &mut state.feeds, enabled)?;
    // An identical post retrieves the stored outcome without another dispatch.
    let entry = core.post(&roster, "test-agent", &message, &now()?)?;
    if matches!(entry["delivery"].s(), "queued" | "rung") {
        let feed = state.feeds.get_mut("hermes").ok_or(Error("refused"))?;
        if let Ok(receipt) = feed.agent_receipt(&id) {
            core.db.put(&format!("hermes-receipt/{id}"), &receipt)?;
            let picked_up = receipt["receipt"]["level"].s() == "picked up";
            println!("{}", receipt.with("messageId", id).with("sessionId", sid));
            return require(picked_up, "pickup pending");
        }
    }
    let result = obj!("messageId"=>id,"sessionId"=>sid,"delivery"=>&entry["delivery"],"error"=>"pickup unconfirmed");
    println!("{result}");
    Err(Error("pickup unconfirmed"))
}

pub fn run(dir: &Path, args: &[String]) -> Result<()> {
    if !dir.try_exists()? {
        fs::DirBuilder::new().mode(0o700).create(dir)?;
    }
    private(dir)?;
    let mut feeds: Vec<Box<dyn Feed>> = vec![];

    let mut config = None;
    let mut hermes = None;
    let mut jar = None;
    let mut list_sessions = false;
    let mut target = None;
    let mut enabled = false;
    let mut read_only = false;
    let mut allow_actions = false;
    let mut axi = None;
    let mut options = args.iter();
    while let Some(flag) = options.next() {
        match flag.as_str() {
            "--axi" if axi.is_none() => {
                axi = Some(PathBuf::from(
                    options.next().ok_or(Error("expected executable"))?,
                ))
            }
            "--allow-actions" => allow_actions = true,
            "--hermes" if hermes.is_none() => {
                let port = options
                    .next()
                    .and_then(|s| s.parse::<u16>().ok())
                    .filter(|p| *p > 0)
                    .ok_or(Error("expected loopback port"))?;
                hermes = Some(crate::hermes::Hermes::new(port));
            }
            "--hermes-cookie-file" if jar.is_none() => {
                jar = Some(PathBuf::from(
                    options.next().ok_or(Error("expected cookie file"))?,
                ));
            }
            "--hermes-sessions" => list_sessions = true,
            "--send-hermes" if target.is_none() => {
                target = Some(options.next().ok_or(Error("expected session ID"))?.as_str());
            }
            "--agents" if config.is_none() => {
                let path = options.next().ok_or(Error("expected roster"))?;
                config = Some(parse(&fs::read_to_string(path)?)?);
                feeds.push(Box::new(crate::broker::Inbox(Store::open(dir)?)));
            }
            "--allow-sends" => enabled = true,
            "--read-only" => read_only = true,
            "--fixture" => feeds.push(Box::new(Sample)),
            _ => return Err(Error("unknown source")),
        }
    }
    require(
        !read_only || !enabled && !allow_actions,
        "conflicting modes",
    )?;
    let mut messages = None;
    if let Some(path) = axi {
        let mut feed = crate::axi::Axi::new(dir, path.clone())?;
        if allow_actions {
            let sender = crate::axi::Messages::new(path)?;
            feed.action_path = sender.guard.clone();
            messages = Some(sender);
        }
        feeds.push(Box::new(feed));
    }
    if let Some(path) = jar {
        hermes = Some(hermes.ok_or(Error("expected --hermes"))?.with_jar(path)?);
    }
    if list_sessions || target.is_some() {
        require(
            config.is_none() && list_sessions != target.is_some(),
            "conflicting modes",
        )?;
        return hermes_test(
            dir,
            hermes.ok_or(Error("expected --hermes"))?,
            target,
            enabled,
        );
    }
    if let Some(feed) = hermes {
        feeds.push(Box::new(feed));
    }
    let mut state = Screens::open(dir, feeds)?;
    state.read_only = read_only;
    state.actions = allow_actions;
    state.messages = messages;
    if let Some(cfg) = config {
        state.broker = Some(crate::broker::Broker::open(&state.core, &cfg, enabled)?);
    }
    for (&name, feed) in &mut state.feeds {
        state.core.reader_lost(name)?;
        if feed.poll(&mut state.core).is_err() {
            state.core.reader_lost(name)?;
        }
    }
    let mut roles = vec!["read", "decision"];
    if !read_only && state.broker.is_some() {
        roles.push("agent");
    }
    let server = Arc::new(Mutex::new(state));
    for role in roles {
        let listener = bind(dir, role)?;
        let local = server.clone();
        thread::spawn(move || accept(local, listener, role));
        // Exercise framing and the request handler before publishing any capability.
        let link = UnixStream::connect(dir.join(format!("{role}.sock")))?;
        link.set_read_timeout(Some(Duration::from_secs(5)))?;
        write_frame(&link, &obj!("op"=>"ready"))?;
        require(
            read_frame(link)?["error"].s() == "starting",
            "owner offline",
        )?;
    }
    {
        let mut state = server.lock().map_err(|_| Error("owner offline"))?;
        if !read_only && let Some(broker) = &mut state.broker {
            broker.publish(dir)?;
        }
        state.ready = true;
    }
    loop {
        thread::sleep(Duration::from_millis(80));
        let mut state = server.lock().map_err(|_| Error("owner offline"))?;
        if let Screens {
            messages: Some(messages),
            core,
            ..
        } = &mut *state
        {
            messages.collect(core)?;
        }
        let Screens {
            core,
            feeds,
            broker,
            ..
        } = &mut *state;
        for (&name, feed) in feeds.iter_mut() {
            if feed.tick(core).is_err() {
                let _ = core.reader_lost(name);
            }
        }
        if !read_only && let Some(b) = broker {
            let _ = b.tick(core, feeds);
        }
    }
}

#[cfg(test)]
#[path = "screens/native_tests.rs"]
mod native_tests;
