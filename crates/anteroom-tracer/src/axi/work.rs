//! Read-only display data. Provider records may contain private paths and host names.
use super::*;

const RECENT_DONE: usize = 8;
const LANES: [&str; 4] = ["working", "waiting", "queued", "done"];

pub(super) fn card(raw: &V) -> V {
    let actions: Vec<V> = raw["actions"]
        .list()
        .iter()
        .map(|a| a["label"].s().into())
        .collect();
    let thread = match &raw["thread"] {
        V::Array(lines) => lines
            .iter()
            .map(|line| {
                if let V::Text(text) = line {
                    text.clone()
                } else {
                    format!("{} · {}", line["who"].s(), line["text"].s())
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        text => text.s().to_owned(),
    };
    obj!("id"=>&raw["id"], "kind"=>raw["kind"].s(), "from"=>raw["from"].s(),
         "title"=>&raw["title"], "body"=>&raw["body"], "thread"=>thread, "actions"=>actions)
}

pub(super) fn allowance(path: &Path) -> Result<V> {
    let data = command_read(path, &["allowance", "--json"], LIMIT, DEADLINE)?;
    let V::Array(rows) = &data["allowance"] else {
        return Err(Error("stale"));
    };
    let n = rows.len();
    require(
        data["count"].s() == format!("{n} of {n}")
            || n == 0 && data["count"].s() == "0 providers signed in",
        "stale",
    )?;
    let mut result = Vec::new();
    for row in rows {
        require(!row["provider"].s().trim().is_empty(), "stale")?;
        result.push(
            obj!("provider"=>row["provider"].s(),"left"=>row["left"].s(),
            "pace"=>row["pace"].s(),"resets"=>row["resets"].s()),
        );
    }
    Ok(result.into())
}

pub(super) fn stored(c: &Core) -> Result<V> {
    let mut view = c.db.get("axi-work")?;
    // Discard old detail caches that could include tool output before reusing them.
    if view["projects"]
        .list()
        .iter()
        .flat_map(|p| p["tasks"].list())
        .flat_map(|t| t["lines"].list())
        .any(|line| !report(line))
    {
        view = view.with("projects", vec![]).with("freshness", "stale");
    }
    if view == V::Null {
        return Ok(
            obj!("version"=>1,"freshness"=>"stale","projects"=>vec![],"chiefCardId"=>V::Null,"cards"=>vec![]),
        );
    }
    Ok(view)
}

pub(crate) fn screen(c: &Core) -> Result<V> {
    let view = stored(c)?;
    if c.health(NAME).is_err() {
        return Ok(view.with("freshness", "stale"));
    }
    Ok(view)
}

#[derive(Default)]
struct Project {
    name: String,
    counts: [i64; 4],
    tasks: Vec<V>,
}

impl Project {
    fn view(self, key: String) -> V {
        let mut counts = V::object();
        for (lane, n) in LANES.into_iter().zip(self.counts) {
            counts = counts.with(lane, n);
        }
        let latest = self
            .tasks
            .iter()
            .filter_map(|t| t["lines"].list().first())
            .map(|line| line["at"].s())
            .max()
            .map(V::from)
            .unwrap_or_default();
        obj!("key"=>key,"name"=>self.name,"counts"=>counts,"latestAt"=>latest,"tasks"=>self.tasks)
    }
}

fn details(path: &Path, row: &V, prior: &V) -> Result<V> {
    let key = row["key"].s();
    let task = command_read(path, &["task", "show", key, "--json"], LIMIT, DEADLINE)?;
    require(
        task["key"] == row["key"] && task["lane"] == row["lane"],
        "stale",
    )?;
    let (freshness, lines) = match crew_lines(path, key) {
        Ok(lines) => ("fresh", lines),
        Err(_) => ("stale", prior["lines"].list().to_vec()),
    };
    Ok(
        obj!("freshness"=>freshness,"status"=>task["status"].s(),"goal"=>task["goal"].s(),
        "outcome"=>task["outcome"].s(),"lines"=>lines),
    )
}

fn report(line: &V) -> bool {
    matches!(line["kind"].s(), "said" | "report" | "sent") && !line["text"].s().trim().is_empty()
}

fn crew_lines(path: &Path, key: &str) -> Result<Vec<V>> {
    let crew = command_read(path, &["task", "crewmate", key, "--json"], LIMIT, DEADLINE)?;
    require(
        crew["key"].s() == key && matches!(crew["lines"], V::Array(_)),
        "stale",
    )?;
    let mut lines = vec![];
    for line in crew["lines"].list() {
        if !report(line) {
            continue;
        }
        require(!line["at"].s().is_empty(), "stale")?;
        lines.push(obj!("at"=>&line["at"], "kind"=>&line["kind"], "text"=>&line["text"]));
    }
    // The command prints UTC timestamps in the same ISO format.
    lines.sort_by(|a, b| b["at"].s().cmp(a["at"].s()));
    lines.truncate(6);
    Ok(lines)
}

pub(super) fn projects(
    path: &Path,
    rows: &[V],
    previous: &V,
    retry_missing: bool,
) -> Result<Vec<V>> {
    let list = command_read(path, &["project", "list", "--json"], LIMIT, DEADLINE)?;
    let V::Array(names) = &list["projects"] else {
        return Err(Error("stale"));
    };
    let n = names.len();
    require(
        list["count"].s() == format!("{n} of {n}") || n == 0 && list["count"].s() == "0 projects",
        "stale",
    )?;
    let mut projects = BTreeMap::new();
    for p in names {
        let key = p["key"].s();
        require(valid_id(key) && !p["name"].s().is_empty(), "stale")?;
        let name = p["name"].s();
        let project = projects.entry(key.to_owned()).or_insert_with(|| Project {
            name: name.into(),
            ..Project::default()
        });
        require(project.name == name, "stale")?;
    }
    let old: BTreeMap<_, _> = previous
        .list()
        .iter()
        .flat_map(|p| p["tasks"].list())
        .map(|t| (t["key"].s(), t))
        .collect();
    let mut done = 0;
    let start = Instant::now();
    for row in rows {
        let key = row["key"].s();
        let prefix = key.rsplit_once('-').map_or(key, |(prefix, _)| prefix);
        let project = projects.entry(prefix.to_owned()).or_default();
        let lane = match row["lane"].s() {
            "backlog" => "queued",
            lane => lane,
        };
        let index = LANES
            .iter()
            .position(|&l| l == lane)
            .ok_or(Error("stale"))?;
        project.counts[index] += 1;
        if lane == "done" {
            done += 1;
            if done > RECENT_DONE {
                continue;
            }
        }
        let title = row["title"].s();
        let activity = row["activity"].s();
        let prior = old.get(key).copied().unwrap_or(&V::Null);
        if (prior["freshness"].s() == "fresh" || !retry_missing)
            && prior["title"].s() == title
            && prior["activity"].s() == activity
            && prior["lane"].s() == lane
        {
            project.tasks.push(prior.clone());
            continue;
        }
        let detail = if start.elapsed() < Duration::from_secs(25) {
            details(path, row, prior)
        } else {
            Err(Error("stale"))
        };
        let task = detail.unwrap_or_else(|_| obj!("freshness"=>"stale","status"=>prior["status"].s(),
            "goal"=>prior["goal"].s(),"outcome"=>prior["outcome"].s(),"lines"=>prior["lines"].list().to_vec()));
        project.tasks.push(
            task.with("key", key)
                .with("title", title)
                .with("lane", lane)
                .with("activity", activity),
        );
    }
    Ok(projects.into_iter().map(|(key, p)| p.view(key)).collect())
}
