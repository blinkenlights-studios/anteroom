use super::*;

pub fn start(exe: &Path, dir: &Path, owner: &str) -> Result<Client> {
    let c = Client::start(exe, dir, owner)?;
    c.call("admin", &obj!("op"=>"configure"))?;
    Ok(c)
}
pub fn hold(c: &Client) -> Result<()> {
    let command = "Format the sample document";
    let event = example("event")?
        .with("kind", "approval")
        .with("payload", obj!("command"=>command));
    let ask = example("ask")?
        .with("kind", "permission")
        .with("detail", command);
    c.call("intake", &obj!("op"=>"hold","event"=>event,"ask"=>ask))?;
    Ok(())
}
pub fn settle(c: &Client) -> Result<()> {
    let event = example("event")?
        .with("id", "settled")
        .with("kind", "answered")
        .with("payload", obj!());
    c.call("intake", &obj!("op"=>"settle","event"=>event))?;
    Ok(())
}
pub fn decide(c: &Client, role: &str, device: &str, raw: &str) -> Result<V> {
    c.call(
        role,
        &obj!("op"=>"decide","transport"=>transport(device,"decide",obj!("body"=>raw))),
    )
}
fn sync(a: &Client, b: &Client, cursor: i64) -> Result<V> {
    let t = transport("peer", "read", obj!("cursor"=>cursor));
    let batch = a.call("replica", &obj!("op"=>"pull","transport"=>t))?;
    b.call(
        "replica",
        &obj!("op"=>"apply","batch"=>batch,"full"=>cursor==0),
    )?;
    b.call("read", &obj!("op"=>"union"))
}
pub fn pair(exe: &Path) -> Result<V> {
    let scratch = Scratch::new()?;
    let a = start(exe, &scratch.0.join("a"), "core-1")?;
    let b = start(exe, &scratch.0.join("b"), "core-2")?;
    hold(&a)?;
    let local = a.call("read", &obj!("op"=>"snapshot"))?;
    let copy = sync(&a, &b, 0)?;
    require(
        local["items"] == copy["items"] && copy["items"].list().len() == 1,
        "row mismatch",
    )?;
    let row = &copy["items"].list()[0];
    let detail = a.call(
        "read",
        &obj!("op"=>"detail","key"=>&row["key"],"revision"=>&row["revision"]),
    )?;
    require(
        detail["owner"].s() == "core-1"
            && detail["ask"]["id"] == row["askId"]
            && !detail["ask"]["detail"].s().is_empty(),
        "detail mismatch",
    )?;
    let d = example("decision-envelope")?;
    require(
        decide(&a, "intake", "device-1", &d.to_string()) == Err(Error("refused")),
        "intake crossed boundary",
    )?;
    require(
        decide(&b, "decision", "device-1", &d.to_string()).is_err(),
        "replica accepted decision",
    )?;
    let result = decide(&a, "decision", "device-1", &d.to_string())?;
    require(result["level"].s() == "rung", "incorrect delivery")?;
    let hook = a.hook()?;
    require(
        hook["operationId"] == d["operationId"]
            && hook["answer"] == obj!("choice"=>&d["decision"]["choice"]),
        "wrong hook",
    )?;
    let loser = d
        .clone()
        .with("operationId", "operation-2")
        .with("caller", obj!("kind"=>"screen","deviceId"=>"device-2"))
        .with("decision", d["decision"].clone().with("choice", "green"));
    require(
        decide(&a, "other-screen", "device-2", &loser.to_string())
            == Err(Error("already answered")),
        "second choice won",
    )?;
    let proof = a.call("intake", &obj!("op"=>"pickup","id"=>&d["operationId"]))?;
    require(proof["level"].s() == "picked up", "pickup missing")?;
    settle(&a)?;
    let end = sync(&a, &b, copy["cursor"]["core-1"].n())?;
    let owner = a.call("read", &obj!("op"=>"snapshot"))?;
    let calls = a.call("admin", &obj!("op"=>"calls"))?;
    require(
        calls.n() == 1
            && end["items"].list().is_empty()
            && owner["items"] == end["items"]
            && owner["cursor"]["core-1"] == end["cursor"]["core-1"],
        "diverged",
    )?;
    Ok(
        obj!("ask"=>&row["askId"],"cursor"=>&end["cursor"],"calls"=>calls,"level"=>&proof["level"],"loser"=>"already answered"),
    )
}
