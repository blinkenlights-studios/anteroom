#![forbid(unsafe_code)]
use anteroom_core::{drafts::reviewed, *};
use anteroom_tracer::{
    read_frame,
    screens::{SCREEN, private},
    write_frame,
};
use std::{os::unix::net::UnixStream, path::Path, process::ExitCode, time::Duration};

fn call(dir: &Path, role: &str, msg: &V) -> Result<V> {
    let link = UnixStream::connect(dir.join(format!("{role}.sock")))?;
    link.set_read_timeout(Some(Duration::from_secs(45)))?;
    write_frame(&link, msg)?;
    let response = read_frame(link)?;
    if response.has("ok") {
        Ok(response["ok"].clone())
    } else {
        Ok(response)
    }
}
fn answer(args: &[String], id: &str, d: &V, target: &V) -> Result<(&'static str, V)> {
    let a = &d["ask"];
    let envelope = obj!("version"=>1,"operationId"=>id);
    if let [flag, value] = args
        && matches!(flag.as_str(), "--text" | "--pick")
    {
        let mut draft = obj!("version"=>1,"recipient"=>&a["source"],"session"=>&a["sessionId"],"revision"=>&a["revision"],
 "expiresAt"=>&a["expiresAt"],"askId"=>&a["id"],"occurrence"=>&d["key"]["occurrence"],"question"=>&a["title"],"text"=>value.as_str());
        if flag == "--pick" {
            draft = draft.with("choice", value.as_str());
        }
        return Ok(("reply", envelope.with("draft", reviewed(&draft)?)));
    }
    let [action, choice, fields @ ..] = args else {
        return Err(Error("expected --action and answers"));
    };
    require(
        action == "--action" && fields.len().is_multiple_of(2),
        "refused",
    )?;
    let mut answers = V::object();
    for pair in fields.as_chunks::<2>().0 {
        let (name, value) = pair[1]
            .split_once('=')
            .ok_or(Error("expected name=value"))?;
        let q = d["render"]["questions"]
            .list()
            .iter()
            .find(|q| q["name"].s() == name)
            .ok_or(Error("refused"))?;
        let checkbox = q["kind"].s() == "checkbox";
        require(
            pair[0] == if checkbox { "--pick" } else { "--text" },
            "refused",
        )?;
        let mut values = answers[name].list().to_vec();
        if !checkbox || !value.is_empty() {
            values.push(value.into());
        }
        answers = answers.with(name, values);
    }
    Ok((
        "form",
        envelope
            .with("target", target)
            .with("action", choice.as_str())
            .with("reviewed", true)
            .with("offerHash", &d["offerHash"])
            .with("answers", answers),
    ))
}
fn run(args: &[String]) -> Result<V> {
    let [flag, path, command, rest @ ..] = args else {
        return Err(Error("expected --dir PATH list|show|decide|answer"));
    };
    require(flag == "--dir", "expected --dir")?;
    let dir = Path::new(path);
    private(dir)?;
    if command == "agent" {
        let [flag, path, tool, args] = rest else {
            return Err(Error("expected --binding FILE TOOL JSON"));
        };
        require(flag == "--binding", "refused")?;
        return anteroom_tracer::broker::Client::open(dir, Path::new(path))?
            .call(tool, &parse(args)?);
    }
    if matches!(command.as_str(), "watch" | "sources" | "work") && rest.is_empty() {
        return call(dir, "read", &obj!("op"=>command.as_str()));
    }
    if command == "ready" {
        let probe = obj!("op"=>"ready");
        let r = call(dir, "read", &probe)?;
        require(
            r["pid"].n() > 0
                && (rest.is_empty() || rest == [r["pid"].n().to_string()])
                && r == call(dir, "decision", &probe)?,
            "owner offline",
        )?;
        return Ok(r);
    }
    let snap = call(dir, "read", &obj!("op"=>"snapshot"))?;
    if snap.has("error") || (command == "list" && rest.is_empty()) {
        return Ok(snap);
    }
    let [row, values @ ..] = rest else {
        return Err(Error("expected row"));
    };
    let item = snap["items"]
        .list()
        .iter()
        .find(|i| {
            if i["kind"].s() == "note" {
                i["key"]["occurrence"].s() == row
            } else {
                i["askId"].s() == row
            }
        })
        .ok_or(Error("superseded"))?;
    let detail = call(
        dir,
        "read",
        &obj!("op"=>"detail","key"=>&item["key"],"revision"=>&item["revision"]),
    )?;
    if detail.has("error") || (command == "show" && values.is_empty()) {
        return Ok(detail);
    }
    require(!detail.has("note"), "refused")?;
    let ask = &detail["ask"];
    require(ask["id"] == item["askId"], "superseded")?;
    let target = obj!("key"=>&item["key"],"revision"=>&item["revision"],"askId"=>&ask["id"],"expiresAt"=>&ask["expiresAt"]);
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| Error("id failure"))?;
    let id = format!("{:032x}", u128::from_be_bytes(bytes));
    let (op, body) = match (command.as_str(), values) {
        ("decide", [choice]) => (
            "decide",
            obj!("version"=>1,"channel"=>"decision","operationId"=>&*id,
 "caller"=>obj!("kind"=>"screen","deviceId"=>SCREEN),"target"=>target,"decision"=>obj!("scope"=>"one-shot","choice"=>choice.as_str())),
        ),
        ("answer", _) => answer(values, &id, &detail, &target)?,
        _ => {
            return Err(Error(
                "expected show ROW, decide ROW CHOICE or answer ROW --text/--pick VALUE",
            ));
        }
    };
    let reply = call(dir, "decision", &obj!("op"=>op,"body"=>body.to_string()))
        .unwrap_or_else(|_| obj!("error"=>"unknown"));
    Ok(reply.with("operationId", id))
}
fn main() -> ExitCode {
    let out =
        run(&std::env::args().skip(1).collect::<Vec<_>>()).unwrap_or_else(|e| obj!("error"=>e.0));
    println!("{out}");
    if out.has("error") {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
