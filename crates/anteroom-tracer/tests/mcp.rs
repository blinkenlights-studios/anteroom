mod common;
use common::Server;
#[path = "common/mcp.rs"]
mod mcp;
use anteroom_core::obj;
use anteroom_tracer::Scratch;
use mcp::*;
use serde_json::json;

#[test]
fn bound_tools_and_cli() {
    let mut s = Server::start(Scratch::new().unwrap(), &["--agents", ROSTER]);
    let mut crew = Mcp::open(&s, "crew");
    let mut reviewer = Mcp::open(&s, "reviewer");
    for who in ["president", "reviewer", "crew"] {
        let mut forged = send("a");
        forged["from"] = json!(who);
        assert_eq!(crew.call("send_message", forged)["error"], "refused");
    }
    let result = crew.call("send_message", send("a"));
    assert_eq!(result["message"]["from"], "crew");
    assert_eq!(result["delivery"], "recorded");
    assert_eq!(result, crew.call("send_message", send("a")));
    let thread = json!({"goalId":"atlas"});
    assert_eq!(
        reviewer.call("read_thread", thread.clone())["messages"][0]["pickedUp"],
        true
    );
    assert_eq!(
        reviewer.call("report_done", words("done"))["message"]["to"]["goal"],
        "atlas"
    );
    assert_eq!(
        crew.call("ask_president", words("ask"))["delivery"],
        "inbox"
    );
    assert_eq!(s.cli(&["list"], true)["items"].list().len(), 1);
    s.cli(&["answer", "urgent-ask", "--text", "Proceed"], true);
    let path = s.0.0.join("bindings/mate");
    let out = s.cli(
        &[
            "agent",
            "--binding",
            path.to_str().unwrap(),
            "read_thread",
            &thread.to_string(),
        ],
        true,
    );
    assert_eq!(out["messages"].list()[2]["presidentAnswer"].s(), "Proceed");
    assert_eq!(
        s.rpc("agent.sock", obj!("op"=>"snapshot","binding"=>"crew"))["error"].s(),
        "refused"
    );
    assert_eq!(
        s.rpc("read.sock", obj!("op"=>"read_thread"))["error"].s(),
        "refused"
    );
    s.restart(&["--agents", ROSTER]);
    assert_eq!(crew.call("read_thread", thread.clone())["error"], "refused");
    let mut crew = Mcp::open(&s, "crew");
    assert_eq!(
        crew.call("read_thread", thread)["messages"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}
