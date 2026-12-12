mod common;
use anteroom_core::obj;
use anteroom_tracer::Scratch;
use common::Server;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, TcpListener},
    thread,
    time::Duration,
};
use tungstenite::{
    Message,
    handshake::server::{Request, Response},
};

fn gateway(status: &'static str, choice: &'static str) -> (Server, thread::JoinHandle<usize>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let worker = thread::spawn(move || {
        let (mut ticket, _) = listener.accept().unwrap();
        let mut input = BufReader::new(&ticket);
        let mut line = String::new();
        input.read_line(&mut line).unwrap();
        assert_eq!(
            line,
            "POST /api/webapp/socket-ticket?socket=gateway HTTP/1.1\r\n"
        );
        loop {
            line.clear();
            assert!(input.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
        }
        let data = r#"{"ticket":"fixture","ttl_seconds":30}"#;
        write!(ticket,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{data}",data.len()).unwrap();
        drop(ticket);
        let (stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut ws =
            tungstenite::accept_hdr(stream, |request: &Request, mut response: Response| {
                assert_eq!(request.uri().to_string(), "/api/ws");
                assert_eq!(
                    request.headers()["sec-websocket-protocol"],
                    "hermes-gateway-v1, hermes-gateway-ticket.fixture"
                );
                response.headers_mut().insert(
                    "sec-websocket-protocol",
                    "hermes-gateway-v1".parse().unwrap(),
                );
                Ok(response)
            })
            .unwrap();
        let prompt = json!({"kind":"approval","execution_generation":7,"prompt_id":"p","command":"printf example","description":"Show example","choices":["once","deny","session","always"],"timeout_s":300});
        let event = |seq: i64, kind: &str, payload: Value| {
            Message::text(json!({"jsonrpc":"2.0","method":"event","params":{"type":kind,"session_id":"work","replay_epoch":"epoch","seq":seq,"payload":payload}}).to_string())
        };
        let mut calls = 0;
        let mut resumes = 0;
        while let Ok(frame) = ws.read() {
            let rpc: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
            assert_eq!(rpc["jsonrpc"], "2.0");
            let params = &rpc["params"];
            let result = match rpc["method"].as_str().unwrap() {
                "session.active_list" => {
                    assert_eq!(params, &json!({}));
                    json!({"sessions":[{"id":"work","session_key":"work","status":"waiting","last_active":1000.25,"started_at":1000.1}]})
                }
                "session.resume" => {
                    assert_eq!(params, &json!({"session_id":"work","omit_messages":true}));
                    resumes += 1;
                    let mut prompts = vec![];
                    let mut seq = 1;
                    if resumes == 1 {
                        ws.send(event(2, "approval.request", prompt.clone()))
                            .unwrap();
                    } else if calls == 0 {
                        prompts.push(prompt.clone());
                        seq = 2;
                        if status == "withdrawn" && resumes >= 3 {
                            ws.send(event(
                                3,
                                "approval.settled",
                                json!({"prompt_id":"p","execution_generation":7}),
                            ))
                            .unwrap();
                        } else {
                            ws.send(event(
                                3,
                                "approval.settled",
                                json!({"prompt_id":"p","execution_generation":6}),
                            ))
                            .unwrap();
                        }
                    } else {
                        seq = 4;
                    }
                    json!({"session_id":"work","stored_session_id":"work","messages":[],"messages_omitted":true,"running":true,"execution_generation":7,"last_sequence":seq,"replay_epoch":"epoch","prompts":prompts,"pending":[],"open_requests":[]})
                }
                "approval.respond" => {
                    assert_eq!(
                        params,
                        &json!({"session_id":"work","execution_generation":7,"prompt_id":"p","choice":choice})
                    );
                    calls += 1;
                    ws.send(event(
                        4,
                        "approval.settled",
                        json!({"prompt_id":"p","execution_generation":7}),
                    ))
                    .unwrap();
                    if status == "lost" {
                        break;
                    }
                    if status == "mismatch" {
                        json!({"status":"resolved","prompt_id":"other"})
                    } else {
                        json!({"status":status,"prompt_id":"p"})
                    }
                }
                _ => panic!("unexpected method"),
            };
            ws.send(Message::text(
                json!({"jsonrpc":"2.0","id":rpc["id"],"result":result}).to_string(),
            ))
            .unwrap();
        }
        calls
    });
    (
        Server::start(Scratch::new().unwrap(), &["--hermes", &port.to_string()]),
        worker,
    )
}
#[test]
fn gateway_approval() {
    let (s, worker) = gateway("resolved", "once");
    let snap = s.cli(&["list"], true);
    let id = snap["items"].list()[0]["askId"].s();
    let d = s.cli(&["show", id], true);
    assert_eq!(d["ask"]["kind"].s(), "permission");
    assert_eq!(
        s.rpc("read.sock", obj!("op"=>"sources"))["ok"]["hermes"].s(),
        "fresh"
    );
    assert_eq!(d["ask"]["detail"].s(), "printf example");
    assert_eq!(d["ask"]["options"].list().len(), 2);
    s.cli(&["decide", id, "always"], false);
    let receipt = s.cli(&["decide", id, "once"], true);
    assert_eq!(receipt["level"].s(), "picked up");
    assert!(s.cli(&["list"], true)["items"].list().is_empty());
    drop(s);
    assert_eq!(worker.join().unwrap(), 1);
}
fn race(status: &'static str, reason: &str) {
    let (s, worker) = gateway(status, "deny");
    let snap = s.cli(&["list"], true);
    let id = snap["items"].list()[0]["askId"].s();
    let response = s.cli(&["decide", id, "deny"], false);
    assert_eq!(response["error"].s(), reason);
    let r = s.rpc(
        "read.sock",
        obj!("op"=>"receipt","id"=>&response["operationId"]),
    );
    if reason == "unknown" {
        assert_eq!(r["error"].s(), reason);
    } else {
        assert_eq!(r["ok"]["state"].s(), reason);
    }
    drop(s);
    assert_eq!(worker.join().unwrap(), 1);
}
#[test]
fn other_viewer() {
    race("already_resolved", "already answered")
}
#[test]
fn mismatch_response() {
    race("mismatch", "unknown")
}
#[test]
fn lost_response() {
    race("lost", "unknown")
}
#[test]
fn withdrawn_before_send() {
    let (s, worker) = gateway("withdrawn", "once");
    let snap = s.cli(&["list"], true);
    let id = snap["items"].list()[0]["askId"].s();
    assert_eq!(
        s.cli(&["decide", id, "once"], false)["error"].s(),
        "superseded"
    );
    drop(s);
    assert_eq!(worker.join().unwrap(), 0);
}
