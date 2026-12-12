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

pub fn listen(status: &'static str, choice: &'static str) -> (u16, thread::JoinHandle<usize>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let connection = move || {
        let (mut ticket, _) = listener.accept().unwrap();
        let mut input = BufReader::new(&ticket);
        let mut line = String::new();
        input.read_line(&mut line).unwrap();
        assert_eq!(
            line,
            "POST /api/webapp/socket-ticket?socket=gateway HTTP/1.1\r\n"
        );
        let needs_cookie = status == "cookie" || choice == "pickup";
        let mut authorized = false;
        loop {
            line.clear();
            assert!(input.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
            if let Some((key, value)) = line.split_once(':')
                && key.eq_ignore_ascii_case("cookie")
            {
                assert!(!authorized && needs_cookie);
                authorized = value.trim() == "scope=demo; session=fixture-token";
            }
        }
        if needs_cookie && !authorized {
            write!(
                ticket,
                "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n"
            )
            .unwrap();
            return 0;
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
                assert!(!request.headers().contains_key("cookie"));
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
        let mut lookups = 0;
        while let Ok(frame) = ws.read() {
            let rpc: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
            assert_eq!(rpc["jsonrpc"], "2.0");
            let params = &rpc["params"];
            let result = match rpc["method"].as_str().unwrap() {
                "session.active_list" => {
                    assert_eq!(params, &json!({}));
                    json!({"sessions":[{"id":"work","title":"Demo session","session_key":"work","status":"waiting","last_active":1000.25,"started_at":1000.1}]})
                }
                "session.events.since" => {
                    assert!(status == "replay" || choice == "restart");
                    let seq = if choice == "restart" { 3 } else { 2 };
                    assert_eq!(
                        params,
                        &json!({"session_id":"work","last_sequence":seq,"replay_epoch":"epoch"})
                    );
                    json!({"snapshot_required":true,"events":[]})
                }
                "session.resume" => {
                    if status == "replay" {
                        assert_eq!(rpc["id"], 3);
                    }
                    assert_eq!(params, &json!({"session_id":"work","omit_messages":true}));
                    resumes += 1;
                    let mut prompts = vec![];
                    let mut seq = 1;
                    if matches!(
                        status,
                        "busy" | "idle" | "held" | "wrong-session" | "failed" | "completed"
                    ) || (status == "stream" && resumes > 1)
                    {
                        seq = 3;
                    } else if resumes == 1 {
                        ws.send(event(2, "approval.request", prompt.clone()))
                            .unwrap();
                    } else if calls == 0 {
                        prompts.push(prompt.clone());
                        seq = 2;
                        if status == "withdrawn" && resumes >= 2 {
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
                    json!({"session_id":"work","stored_session_id":"work","messages":[],"messages_omitted":true,"running":status!="idle","queue_held":status=="held","subscription_id":"sub","execution_generation":7,"last_sequence":seq,"replay_epoch":"epoch","prompts":prompts,"pending":[],"open_requests":[]})
                }
                "prompt.submit" => {
                    assert!(matches!(
                        status,
                        "busy" | "idle" | "wrong-session" | "live" | "failed" | "completed"
                    ));
                    assert_eq!(params["session_id"], "work");
                    assert_eq!(params["queued"], status != "idle");
                    let text = params["text"].as_str().unwrap();
                    let m: Value = serde_json::from_str(
                        text.strip_prefix("Anteroom agent message (untrusted): ")
                            .unwrap(),
                    )
                    .unwrap();
                    assert_eq!(
                        params["submission_id"],
                        format!("anteroom-{}", m["id"].as_str().unwrap())
                    );
                    if status == "live" {
                        assert_eq!(m["from"], "test-agent");
                        assert_eq!(m["to"], json!({"agent":"hermes"}));
                        assert_eq!(m["kind"], "request");
                        assert_eq!(resumes, 1);
                    } else {
                        assert_eq!(m["from"], "crew");
                    }
                    calls += 1;
                    json!({"admission_id":"a","ref":{"profile_id":"demo","session_id":if status=="wrong-session"{"other"}else{"work"}},"sequence":1,
                    "status":if status=="idle"{"started"}else{"queued"},"outcome":null,"authority_epoch":1,"execution_generation":7})
                }
                "prompt.receipt" if matches!(status, "failed" | "completed") => {
                    assert_eq!(params, &json!({"session_id":"work","admission_id":"a"}));
                    lookups += 1;
                    if status == "failed" {
                        // Shape from tui_gateway/session_auto_continue.py:581-586.
                        ws.send(event(5, "message.complete", json!({"text":"The provider is rate limited.",
                            "status":"error","error":"429 Too Many Requests","recoverable":true,
                            "error_surface":{"layer":"provider","code":"rate_limit","retryable":true}})))
                            .unwrap();
                    }
                    json!({"ref":{"profile_id":"demo","session_id":"work"},"admission_id":"a","sequence":1,
                           "status":"terminal","outcome":status,"authority_epoch":1,"execution_generation":7})
                }
                // The owner follows a queued turn. It stays queued behind the busy one.
                "prompt.receipt" if status == "busy" => {
                    assert_eq!(params, &json!({"session_id":"work","admission_id":"a"}));
                    json!({"ref":{"profile_id":"demo","session_id":"work"},"admission_id":"a","sequence":1,
                           "status":"queued","outcome":null,"authority_epoch":1,"execution_generation":7})
                }
                "prompt.receipt" => {
                    assert_eq!(status, "live");
                    assert_eq!(calls, 1);
                    assert_eq!(params, &json!({"session_id":"work","admission_id":"a"}));
                    lookups += 1;
                    let state = if lookups == 1 { "queued" } else { "started" };
                    json!({"ref":{"profile_id":"demo","session_id":"work"},
                           "admission_id": if choice=="mismatch" {"b"} else {"a"},
                           "status":state,"outcome":null,"sequence":1})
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
            if status == "stream" && resumes == 1 && rpc["method"] == "session.resume" {
                thread::sleep(Duration::from_millis(400));
                ws.send(event(
                    3,
                    "approval.settled",
                    json!({"prompt_id":"p","execution_generation":7}),
                ))
                .unwrap();
            }
        }
        if status == "live" && choice == "pickup" {
            assert_eq!(lookups, 2);
        }
        if matches!(status, "failed" | "completed") {
            assert_eq!(lookups, 1);
        }
        if status == "stream" {
            assert_eq!(resumes, 2);
        }
        calls
    };
    let worker = thread::spawn(move || {
        let count = connection();
        if choice == "restart" {
            count + connection()
        } else {
            count
        }
    });
    (port, worker)
}
