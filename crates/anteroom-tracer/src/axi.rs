//! Infinitary command reader. No shell or user-supplied executable from a frame.
use super::*;
pub(crate) mod work;
use crate::screens::{Feed, publish};
use anteroom_core::{
    adapters::{command_bytes, command_read, render},
    intake::valid_id,
};
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

const NAME: &str = "infinitary";
const DEADLINE: Duration = Duration::from_secs(5);
// Each card's last full record, valid only after a complete read.
#[derive(Default)]
struct Known {
    cards: BTreeMap<String, V>,
    order: Vec<String>,
}
pub struct Axi {
    path: PathBuf,
    receipts: Store,
    worker: Option<thread::JoinHandle<Result<Batch>>>,
    retry: Instant,
    last_full: Instant,
    last_check: Instant,
    known: Option<Known>,
    projects: Arc<V>,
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
            last_check: Instant::now(),
            known: None,
            projects: Arc::default(),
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
// The card version `card show` prints: offer and lifecycle, or none. A new
// offer is issued whenever the card's content changes (docs/card-evidence.md:49).
fn row_version(row: &Json) -> Option<String> {
    let part = |k: &str| row[k].as_str().unwrap_or_default().to_owned();
    (row.get("offerId").is_some() || row.get("lifecycleId").is_some())
        .then(|| format!("{}/{}", part("offerId"), part("lifecycleId")))
}
type Json = serde_json::Value;
/// The only pushes the reader watches. `--channel` prints them whole and the
/// cursor moves past every other push (src/core/axi/captainCommands.ts:1105-1114,
/// src/core/axi/commandDoor.ts:327-393). Infinitary pushes card changes only
/// here: the whole open list, and one card's thread with its `cardId`.
pub const CARD_CHANNELS: &str = "inf:cards,inf:cards:thread";
// The door keeps at most 4 MiB of pushes (commandDoor.ts:88); allow for printing.
const WATCH_LIMIT: usize = 16 * LIMIT;
/// What one watch batch requires.
#[derive(Default)]
struct Plan {
    full: bool,
    show: BTreeSet<String>,
    rows: Option<Vec<(String, Option<String>)>>,
}
impl Plan {
    fn add(&mut self, change: &Json) {
        let payload = &change["payload"];
        match change["channel"].as_str().unwrap_or_default() {
            "inf:cards:thread" => match payload["cardId"].as_str().filter(|id| valid_id(id)) {
                Some(id) => {
                    self.show.insert(id.to_owned());
                }
                None => self.full = true,
            },
            // The last whole list in a batch replaces every earlier one.
            "inf:cards" => {
                let rows = payload.as_array().and_then(|rows| {
                    rows.iter()
                        .map(|r| {
                            let id = r["id"].as_str().filter(|id| valid_id(id))?;
                            Some((id.to_owned(), row_version(r)))
                        })
                        .collect::<Option<Vec<_>>>()
                });
                match rows {
                    Some(rows) => self.rows = Some(rows),
                    None => self.full = true,
                }
            }
            // Not requested, but harmless if a door sends them.
            "inf:computers:resources" | "inf:quota" => {}
            "inf:tasks" | "inf:tasks:delta" | "inf:event" => {}
            _ => self.full = true,
        }
    }
}
pub fn watch(path: &Path, after: &str, first: bool) -> Result<V> {
    watch_plan(path, after, first).map(|(stats, _)| stats)
}
// Parsed here, not by the wire codec: whole pushes are large and carry any JSON number.
fn watch_plan(path: &Path, after: &str, first: bool) -> Result<(V, Plan)> {
    let mut args = vec!["watch"];
    if !after.is_empty() {
        args.extend(["--after", after]);
    }
    let wait = if first { "0" } else { "10" };
    args.extend(["--for", wait, "--channel", CARD_CHANNELS, "--json"]);
    let raw = command_bytes(path, &args, WATCH_LIMIT, Duration::from_secs(15))?;
    let w: Json = serde_json::from_slice(&raw).map_err(|_| Error("stale"))?;
    let cursor = w["cursor"].as_str().unwrap_or_default();
    let changes = w["changes"].as_array().ok_or(Error("stale"))?;
    require(
        valid_id(cursor)
            && cursor.len() <= 512
            && (w.get("reloaded").is_none() || w["reloaded"].is_boolean()),
        "stale",
    )?;
    let reload = w["reloaded"] == true;
    // A moved cursor with no changes only passed pushes on other channels.
    let mut plan = Plan {
        full: reload,
        ..Plan::default()
    };
    for change in changes {
        plan.add(change);
    }
    let stats = obj!("cursor"=>cursor,"changes"=>changes.len() as i64,"reloaded"=>reload);
    Ok((stats, plan))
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
    Ok(rows.clone())
}
struct Batch {
    stats: V,
    known: Known,
    cards: Option<Vec<V>>,
    projects: Option<Result<(i64, Vec<V>)>>,
    full: bool,
    shows: i64,
}
#[derive(Clone, Copy, PartialEq)]
enum Check {
    Watch,
    // Confirm the open list and tasks. Show only new cards.
    List,
    Full,
}
impl Axi {
    // Only this worker blocks on the long poll and provider commands.
    fn batch(
        path: &Path,
        after: &str,
        first: bool,
        check: Check,
        known: Option<Known>,
        previous: &V,
        last_check: Instant,
    ) -> Result<Batch> {
        let (stats, plan) = match watch_plan(path, after, first) {
            Ok((w, plan)) => (w.with("mode", "watch"), plan),
            Err(_) => (
                obj!("mode"=>"poll","cursor"=>after,"changes"=>0,"reloaded"=>false),
                Plan::default(),
            ),
        };
        let full = first
            || check == Check::Full
            || plan.full
            || known.is_none()
            || stats["mode"].s() == "poll";
        let (known, mut reshow, listed) = match known {
            Some(known) if !full => {
                let mut reshow = plan.show;
                let listed = if let Some(rows) = plan.rows {
                    for (id, version) in &rows {
                        let same = known.cards.get(id).is_some_and(|raw| {
                            version.as_deref().is_some_and(|v| raw["version"].s() == v)
                        });
                        if !same {
                            reshow.insert(id.clone());
                        }
                    }
                    Some(rows.into_iter().map(|(id, _)| id).collect())
                } else if check == Check::List
                    || reshow.iter().any(|id| !known.cards.contains_key(id))
                {
                    Some(Self::card_ids(path)?)
                } else {
                    None
                };
                (known, reshow, listed)
            }
            _ => (
                Known::default(),
                BTreeSet::new(),
                Some(Self::card_ids(path)?),
            ),
        };
        let mut known = known;
        let mut changed = full;
        if let Some(ids) = listed {
            changed |= known.order != ids;
            known.order = ids;
            let ids: BTreeSet<_> = known.order.iter().collect();
            require(ids.len() == known.order.len(), "stale")?;
            known.cards.retain(|id, _| ids.contains(id));
            reshow.extend(
                known
                    .order
                    .iter()
                    .filter(|id| !known.cards.contains_key(*id))
                    .cloned(),
            );
            // A thread push can name a card that has since closed.
            reshow.retain(|id| ids.contains(id));
        }
        let start = Instant::now();
        let mut shows = 0;
        for id in reshow {
            require(start.elapsed() < Duration::from_secs(25), "stale")?;
            let raw = Self::show_card(path, &id)?;
            shows += 1;
            changed |= known.cards.get(&id) != Some(&raw);
            known.cards.insert(id, raw);
        }
        let cards = if changed {
            let open = known.cards.values().filter(|raw| open(raw));
            Some(open.map(map_card).collect::<Result<Vec<_>>>()?)
        } else {
            None
        };
        let due = first || last_check.elapsed() >= Duration::from_secs(60);
        let refresh = due || stats["changes"].n() > 0 || stats["reloaded"].yes();
        let projects = refresh.then(|| {
            let rows = tasks(path)?;
            Ok((
                rows.len() as i64,
                work::projects(path, &rows, previous, due)?,
            ))
        });
        Ok(Batch {
            stats,
            known,
            cards,
            projects,
            full,
            shows,
        })
    }
    fn apply(&mut self, c: &mut Core, b: Batch) -> Result<()> {
        let old = c.db.get("axi-watch")?;
        let mut count = old["tasks"].n();
        if b.cards.is_some() || b.projects.is_some() {
            let mut view = work::stored(c)?;
            if let Some(cards) = b.cards {
                let display: Vec<_> = b
                    .known
                    .order
                    .iter()
                    .map(|id| &b.known.cards[id])
                    .filter(|raw| open(raw))
                    .map(work::card)
                    .collect();
                let chief = display
                    .iter()
                    .find(|card| card["from"].s() == "your first mate")
                    .map(|card| card["id"].clone())
                    .unwrap_or_default();
                view = view.with("cards", display).with("chiefCardId", chief);
                publish(c, NAME, cards)?;
            }
            if let Some(projects) = b.projects {
                self.last_check = Instant::now();
                view = match projects {
                    Ok((n, rows)) => {
                        count = n;
                        self.projects = Arc::new(rows.into());
                        view.with("projects", self.projects.as_ref())
                            .with("freshness", "fresh")
                    }
                    Err(_) => view.with("freshness", "stale"),
                };
            }
            check("work", &view)?;
            c.db.put("axi-work", &view)?;
        }
        if b.full {
            self.last_full = Instant::now();
        }
        self.known = Some(b.known);
        let reloads = old["reloads"].n().max(0) + i64::from(b.stats["reloaded"].yes());
        if b.stats["mode"].s() == "poll" {
            self.retry = Instant::now() + Duration::from_secs(60);
        }
        let total = old["totalChanges"].n().max(0) + b.stats["changes"].n();
        let stats = b
            .stats
            .with("tasks", count)
            .with("reloads", reloads)
            .with("reads", old["reads"].n().max(0) + 1)
            .with("shows", old["shows"].n().max(0) + b.shows)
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
        self.known = None;
        let cursor = c.db.get("axi-watch")?["cursor"].s().to_owned();
        self.projects = Arc::new(work::screen(c)?["projects"].clone());
        let b = Self::batch(
            &self.path,
            &cursor,
            true,
            Check::Full,
            None,
            &self.projects,
            self.last_check,
        )?;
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
            // Reload everything when unsure. Otherwise confirm quiet lists once a minute.
            let check = if self.last_full.elapsed() >= Duration::from_secs(300)
                || c.health(NAME).is_err()
                || last["mode"].s() == "poll"
            {
                Check::Full
            } else if self.last_check.elapsed() >= Duration::from_secs(60) {
                Check::List
            } else {
                Check::Watch
            };
            // A failed batch loses the cache, so the next one reads everything.
            let known = self.known.take();
            let previous = self.projects.clone();
            let last_check = self.last_check;
            self.worker = Some(thread::spawn(move || {
                Self::batch(
                    &path,
                    last["cursor"].s(),
                    false,
                    check,
                    known,
                    &previous,
                    last_check,
                )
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
