//! Infinitary command reader. No shell or user-supplied executable from a frame.
use super::*;
use crate::screens::{Feed, publish};
use anteroom_core::{
    adapters::{command_bytes, command_read, render},
    intake::valid_id,
};
use std::collections::HashSet;

const NAME: &str = "infinitary";
const DEADLINE: Duration = Duration::from_secs(5);
pub struct Axi {
    path: PathBuf,
    receipts: Store,
    worker: Option<thread::JoinHandle<Result<Batch>>>,
    retry: Instant,
    last_full: Instant,
}
impl Axi {
    pub fn new(dir: &Path, path: PathBuf) -> Result<Self> {
        require(
            path.is_absolute() && path.is_file(),
            "expected absolute executable path",
        )?;
        Ok(Self {
            path,
            worker: None,
            retry: Instant::now(),
            last_full: Instant::now(),
            receipts: Store::open(&dir.join("axi-receipts"))?,
        })
    }
    pub fn list(&self) -> Result<Vec<String>> {
        Self::card_ids(&self.path)
    }
    fn card_ids(path: &Path) -> Result<Vec<String>> {
        let list = command_read(path, &["card", "list", "--json"], LIMIT, DEADLINE)?;
        let V::Array(cards) = &list["cards"] else {
            return Err(Error("stale"));
        };
        let count = cards.len();
        require(
            (count == 0 && list["count"].s() == "0 open cards; nothing waits on you")
                || list["count"].s() == format!("{count} of {count}")
                || list["count"].n() == count as i64,
            "stale",
        )?;
        let mut seen = HashSet::new();
        cards
            .iter()
            .map(|summary| {
                let id = summary["id"].s();
                require(valid_id(id) && seen.insert(id), "stale")?;
                Ok(id.to_owned())
            })
            .collect()
    }
    pub fn show(&self, id: &str) -> Result<V> {
        Self::show_card(&self.path, id)
    }
    fn show_card(path: &Path, id: &str) -> Result<V> {
        require(valid_id(id), "refused")?;
        let raw = command_read(
            path,
            &["card", "show", id, "--full", "--json"],
            LIMIT,
            DEADLINE,
        )?;
        require(raw["id"].s() == id, "stale")?;
        Ok(raw)
    }
}
fn open(raw: &V) -> bool {
    !raw.has("closed")
        || matches!(&raw["closed"], V::Null | V::Bool(false))
        || raw["closed"] == V::from("")
}
pub fn map_card(raw: &V) -> Result<V> {
    let id = raw["id"].s();
    require(
        valid_id(id)
            && !raw["title"].s().is_empty()
            && matches!(raw["body"], V::Text(_))
            && matches!(raw["actions"], V::Array(_))
            && matches!(raw["questions"], V::Array(_)),
        "stale",
    )?;
    let version = raw["version"].s();
    let mut options = vec![];
    let mut recommended = V::Null;
    for action in raw["actions"].list() {
        require(valid_id(action["id"].s()), "stale")?;
        if action["recommended"].yes() {
            require(recommended == V::Null, "stale")?;
            recommended = action["id"].clone();
        }
        options.push(obj!("id"=>&action["id"],"label"=>&action["label"]));
    }
    let mut questions = vec![];
    let mut fields = HashSet::new();
    let mut supported = true;
    for q in raw["questions"].list() {
        let name = q["name"].s();
        require(
            valid_id(name) && !name.contains('=') && fields.insert(name),
            "stale",
        )?;
        let mut question = obj!("name"=>name,"kind"=>&q["kind"]);
        if q.has("label") {
            question = question.with("label", &q["label"]);
        }
        match q["kind"].s() {
            "checkbox" => {
                let values: Vec<V> = match &q["options"] {
                    V::Text(s) => s.split('|').map(V::from).collect(),
                    V::Array(values) => values.clone(),
                    _ => return Err(Error("stale")),
                };
                let mut unique = HashSet::new();
                require(
                    !values.is_empty()
                        && values
                            .iter()
                            .all(|v| valid_id(v.s()) && unique.insert(v.s())),
                    "stale",
                )?;
                question = question.with("options", values);
            }
            "text" => {}
            _ => supported = false,
        }
        questions.push(question);
    }
    let enabled = valid_id(version) && !options.is_empty() && supported && open(raw);
    // The provider's revision is opaque. A changed display gets a distinct occurrence.
    let digest = raw.hash()?;
    let occurrence = format!("axi-{digest}");
    let revision = i64::from_str_radix(&digest[..12], 16).map_err(|_| Error("stale"))?;
    if raw["kind"].s() == "note" {
        let note = obj!("sessionId"=>id,"revision"=>revision,"title"=>&raw["title"],"detail"=>&raw["body"]);
        return Ok(obj!("note"=>note,"kind"=>"note","occurrence"=>format!("note-{digest}")));
    }
    let ask = obj!("version"=>1,"id"=>&*occurrence,"sessionId"=>id,"returnPath"=>id,"kind"=>"question","owner"=>"desktop",
 "source"=>NAME,"title"=>&raw["title"],"detail"=>&raw["body"],"revision"=>revision,"expiresAt"=>"2030-01-01T00:00:00Z","options"=>options);
    check("ask", &ask)?;
    Ok(
        obj!("ask"=>ask,"occurrence"=>occurrence,"kind"=>&raw["kind"],"sourceVersion"=>version,"checked"=>enabled,
 "lookup"=>true,"actionOnly"=>true,"complete"=>true,"questions"=>questions,"recommended"=>recommended),
    )
}
// Only skip positively identified telemetry. A truncated summary is ambiguous.
fn telemetry(change: &V) -> bool {
    match change["channel"].s() {
        "inf:computers:resources" => true,
        "inf:event" => serde_json::from_str::<serde_json::Value>(change["summary"].s())
            .is_ok_and(|event| event["type"] == "crew_counts"),
        _ => false,
    }
}
pub fn watch(path: &Path, after: &str, first: bool) -> Result<V> {
    let mut args = vec!["watch"];
    if !after.is_empty() {
        args.extend(["--after", after]);
    }
    args.extend(["--for", if first { "0" } else { "10" }, "--json"]);
    let w = command_read(path, &args, LIMIT, Duration::from_secs(15))?;
    let cursor = w["cursor"].s();
    require(
        valid_id(cursor)
            && cursor.len() <= 512
            && matches!(w["changes"], V::Array(_))
            && (!w.has("reloaded") || matches!(w["reloaded"], V::Bool(_))),
        "stale",
    )?;
    let changes = w["changes"].list();
    let reload = w["reloaded"].yes();
    let refresh = reload
        || if changes.is_empty() {
            cursor != after
        } else {
            !changes.iter().all(telemetry)
        };
    Ok(obj!("cursor"=>cursor,"changes"=>changes.len() as i64,"reloaded"=>reload,"refresh"=>refresh))
}
pub(crate) fn tasks(path: &Path) -> Result<Vec<V>> {
    let v = command_read(
        path,
        &["task", "list", "--limit", "1000", "--json"],
        LIMIT,
        DEADLINE,
    )?;
    let V::Array(rows) = &v["tasks"] else {
        return Err(Error("stale"));
    };
    let n = rows.len();
    let mut keys = HashSet::new();
    require(
        (v["count"].s() == format!("{n} of {n}") || n == 0 && v["count"].s() == "0 tasks")
            && rows.iter().all(|t| {
                valid_id(t["key"].s())
                    && keys.insert(t["key"].s().to_ascii_uppercase())
                    && !t["lane"].s().is_empty()
            }),
        "stale",
    )?;
    Ok(rows
        .iter()
        .map(|t| obj!("key"=>&t["key"],"lane"=>&t["lane"]))
        .collect())
}
struct Batch {
    stats: V,
    full: Option<(Vec<V>, Vec<V>)>,
}
impl Axi {
    // Only this worker blocks on the long poll and provider commands.
    fn batch(path: &Path, after: &str, first: bool, force: bool) -> Result<Batch> {
        let stats = match watch(path, after, first) {
            Ok(w) => w.with("mode", "watch"),
            Err(_) => obj!("mode"=>"poll","cursor"=>after,"changes"=>0,"reloaded"=>false),
        };
        let full = if first || force || stats["mode"].s() == "poll" || stats["refresh"].yes() {
            let start = Instant::now();
            let mut cards = vec![];
            for id in Self::card_ids(path)? {
                require(start.elapsed() < Duration::from_secs(25), "stale")?;
                let raw = Self::show_card(path, &id)?;
                if open(&raw) {
                    cards.push(map_card(&raw)?);
                }
            }
            Some((cards, tasks(path)?))
        } else {
            None
        };
        Ok(Batch {
            stats: stats.without("refresh"),
            full,
        })
    }
    fn apply(&mut self, c: &mut Core, b: Batch) -> Result<()> {
        let old = c.db.get("axi-watch")?;
        let mut count = old["tasks"].n();
        if let Some((cards, rows)) = b.full {
            count = rows.len() as i64;
            publish(c, NAME, cards)?;
            c.db.put("axi-tasks", &rows.into())?;
            self.last_full = Instant::now();
        }
        let reloads = old["reloads"].n().max(0) + i64::from(b.stats["reloaded"].yes());
        if b.stats["mode"].s() == "poll" {
            self.retry = Instant::now() + Duration::from_secs(2);
        }
        let total = old["totalChanges"].n().max(0) + b.stats["changes"].n();
        let stats = b
            .stats
            .with("tasks", count)
            .with("reloads", reloads)
            .with("reads", old["reads"].n().max(0) + 1)
            .with("totalChanges", total);
        if stats != old {
            c.db.put("axi-watch", &stats)?;
        }
        Ok(())
    }
}
impl Feed for Axi {
    fn name(&self) -> &'static str {
        NAME
    }
    fn poll(&mut self, c: &mut Core) -> Result<()> {
        if c.db.get("reader/infinitary")? == V::Null {
            c.start_reader(NAME, 0)?;
        }
        let b = Self::batch(&self.path, c.db.get("axi-watch")?["cursor"].s(), true, true)?;
        self.apply(c, b)
    }
    fn prepare(&mut self, r: &V) -> Result<()> {
        match r["route"].s() {
            "say" => Ok(()),
            "steer" if valid_id(r["task"].s()) => {
                let row = command_read(
                    &self.path,
                    &["task", "show", r["task"].s(), "--json"],
                    LIMIT,
                    DEADLINE,
                )?;
                require(
                    row["key"] == r["task"]
                        && row["status"].s() == "active"
                        && row["lane"].s() == "working",
                    "refused",
                )
            }
            _ => Err(Error("refused")),
        }
    }
    fn ring(&mut self, r: &V, _: &str, text: &str) -> Result<&'static str> {
        match r["route"].s() {
            "say" => {
                let ack = command_read(&self.path, &["say", text, "--json"], LIMIT, DEADLINE)?;
                require(
                    ack["sent"].s() == "yes" && ack["to"].s() == "your first mate",
                    "unknown",
                )?;
            }
            "steer" => {
                let ack = command_read(
                    &self.path,
                    &["task", "steer", r["task"].s(), text, "--json"],
                    LIMIT,
                    DEADLINE,
                )?;
                require(
                    ack["task"] == r["task"] && ack["steered"].s() == "yes",
                    "unknown",
                )?;
            }
            _ => return Err(Error("refused")),
        }
        Ok("rung")
    }
    fn tick(&mut self, c: &mut Core) -> Result<()> {
        if let Some(worker) = &self.worker {
            if !worker.is_finished() {
                return Ok(());
            }
            let result = self
                .worker
                .take()
                .unwrap()
                .join()
                .map_err(|_| Error("stale"))?;
            self.retry =
                Instant::now() + Duration::from_millis(if result.is_ok() { 120 } else { 500 });
            return self.apply(c, result?);
        }
        if Instant::now() >= self.retry {
            let path = self.path.clone();
            let last = c.db.get("axi-watch")?;
            let force = self.last_full.elapsed() >= Duration::from_secs(30)
                || c.health(NAME).is_err()
                || last["mode"].s() == "poll";
            self.worker = Some(thread::spawn(move || {
                Self::batch(&path, last["cursor"].s(), false, force)
            }));
        }
        Ok(())
    }
}
impl Route for Axi {
    fn ceiling(&self) -> &str {
        "rung"
    }
    fn verify(&self, op: &V) -> Result<()> {
        let card = map_card(&self.show(op["target"]["object"].s())?)?;
        let ask = &card["ask"];
        let current = obj!("key"=>key(&op["target"]),"owner"=>&ask["owner"],"ask"=>ask.clone().without("returnPath"),"render"=>render(&card));
        require(
            !current["render"]["openInSource"].yes()
                && card["occurrence"] == op["target"]["occurrence"]
                && current.hash()? == op["sourceContext"]["canonicalHash"].s()
                && op["action"].s() == "card act",
            "superseded",
        )?;
        self.receipts
            .put(&format!("checked/{}", op["id"].s()), &card["sourceVersion"])
    }
    fn send(&mut self, op: &V, link: Option<&str>) -> Result<V> {
        let id = op["id"].s();
        let version = self.receipts.get(&format!("checked/{id}"))?;
        let target = op["target"]["object"].s();
        let action = op["payload"]["choice"].s();
        require(
            link.is_none() && valid_id(version.s()) && valid_id(target) && valid_id(action),
            "refused",
        )?;
        let mut args = vec!["card", "act", target, action, "--version", version.s()];
        let mut answers = Vec::new();
        if let V::Object(fields) = &op["payload"]["fields"] {
            for (name, values) in fields {
                if values.list().is_empty() {
                    answers.push(format!("{name}="));
                }
                for value in values.list() {
                    answers.push(format!("{name}={}", value.s()));
                }
            }
        }
        for answer in &answers {
            args.extend(["--answer", answer]);
        }
        command_bytes(&self.path, &args, LIMIT, DEADLINE)?;
        let receipt = proof("rung", "versioned card command exited successfully");
        self.receipts.put(&format!("exit/{id}"), &receipt)?;
        Ok(receipt)
    }
    fn lookup(&self, id: &str) -> Result<V> {
        let p = self.receipts.get(&format!("exit/{id}"))?;
        require(p != V::Null, "unknown")?;
        Ok(p)
    }
}
