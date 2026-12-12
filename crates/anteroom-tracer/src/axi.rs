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
}
impl Axi {
    pub fn new(dir: &Path, path: PathBuf) -> Result<Self> {
        require(
            path.is_absolute() && path.is_file(),
            "expected absolute executable path",
        )?;
        Ok(Self {
            path,
            receipts: Store::open(&dir.join("axi-receipts"))?,
        })
    }
    pub fn list(&self) -> Result<Vec<String>> {
        let list = command_read(&self.path, &["card", "list", "--json"], LIMIT, DEADLINE)?;
        let V::Array(cards) = &list["cards"] else {
            return Err(Error("stale"));
        };
        let count = cards.len();
        require(
            list["count"].s() == format!("{count} of {count}") || list["count"].n() == count as i64,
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
        require(valid_id(id), "refused")?;
        let raw = command_read(
            &self.path,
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
impl Feed for Axi {
    fn name(&self) -> &'static str {
        NAME
    }
    fn poll(&mut self, c: &mut Core) -> Result<()> {
        if c.db.get("reader/infinitary")? == V::Null {
            c.start_reader(NAME, 0)?;
        }
        let mut cards = vec![];
        let start = Instant::now();
        for id in self.list()? {
            require(start.elapsed() < Duration::from_secs(25), "stale")?;
            let raw = self.show(&id)?;
            if open(&raw) {
                cards.push(map_card(&raw)?);
            }
        }
        publish(c, NAME, cards)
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
