use super::Server;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdout, Command, Stdio},
};

pub const ROSTER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/agents.json");

pub struct Mcp(Child, BufReader<ChildStdout>);
impl Drop for Mcp {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _ = self.0.wait();
    }
}
impl Mcp {
    pub fn open(s: &Server, who: &str) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_anteroom-mcp"))
            .arg("--dir")
            .arg(&s.0.0)
            .arg("--binding")
            .arg(s.0.0.join("bindings").join(who))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let mut c = Self(child, out);
        let init=c.rpc("initialize",json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"demo","version":"1"}}));
        assert_eq!(init["protocolVersion"], "2025-11-25");
        writeln!(
            c.0.stdin.as_mut().unwrap(),
            "{}",
            json!({"jsonrpc":"2.0","method":"notifications/initialized"})
        )
        .unwrap();
        let list = c.rpc("tools/list", json!({}));
        let names: Vec<_> = list["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "send_message",
                "read_thread",
                "ask_president",
                "report_done"
            ]
        );
        c
    }
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        writeln!(
            self.0.stdin.as_mut().unwrap(),
            "{}",
            json!({"jsonrpc":"2.0","method":method,"id":method,"params":params})
        )
        .unwrap();
        let mut line = String::new();
        assert!(self.1.read_line(&mut line).unwrap() > 0);
        let v: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(v["id"], method);
        v["result"].clone()
    }
    pub fn call(&mut self, name: &str, args: Value) -> Value {
        let v = self.rpc("tools/call", json!({"name":name,"arguments":args}));
        let out: Value = serde_json::from_str(v["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(v["isError"], out.get("error").is_some());
        out
    }
}
pub fn words(id: &str) -> Value {
    json!({"id":id,"goalId":"atlas","expiresAt":"2029-06-01T00:00:00Z","body":"Check the north trail."})
}
pub fn send(id: &str) -> Value {
    let mut m = words(id);
    m["to"] = json!({"agent":"reviewer"});
    m["kind"] = json!("request");
    m["urgency"] = json!("urgent");
    m
}
