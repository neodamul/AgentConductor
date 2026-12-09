use super::*;
use agentconductor::memory::checkpoints::Envelope;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn daemon(memory: Value) -> (u16, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let thread = std::thread::spawn(move || {
        for _ in 0..5 {
            let deadline = std::time::Instant::now() + Duration::from_secs(10);
            let mut client = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        assert!(std::time::Instant::now() < deadline);
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Err(error) => panic!("{error}"),
                }
            };
            client.set_nonblocking(false).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = BufReader::new(&mut client);
            let mut line = String::new();
            request.read_line(&mut line).unwrap();
            let route = line.trim().to_owned();
            let mut size = 0;
            loop {
                line.clear();
                assert!(request.read_line(&mut line).unwrap() != 0);
                if line == "\r\n" {
                    break;
                }
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    size = value.trim().parse().unwrap();
                }
            }
            let (status, response) = if route.starts_with("POST /agentmemory/remember ") {
                assert!(size <= 16384);
                let mut bytes = vec![0_u8; size];
                request.read_exact(&mut bytes).unwrap();
                let body: Value = serde_json::from_slice(&bytes).unwrap();
                for field in ["project", "agentId", "content"] {
                    assert_eq!(body[field], memory[field]);
                }
                ("201 Created", json!({"success":true,"memory":memory}))
            } else if route.starts_with("GET /agentmemory/memories?agentId=") {
                assert!(route.contains(memory["agentId"].as_str().unwrap()));
                ("200 OK", json!({"memories":[memory]}))
            } else {
                assert!(route.starts_with("GET /agentmemory/memories/mem_cli_fixture "));
                ("200 OK", json!({"memory":memory}))
            };
            let body = response.to_string();
            write!(
                client,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    (port, thread)
}

#[test]
fn memory_cli_publishes_reads_discovers_and_deduplicates_scoped_checkpoints() {
    let (root, mut store, mut report) = setup();
    report.plan.agents[0].cooperative = agentconductor::plan::CooperativeMode::CheckpointV1;
    report.plan.agents[0].args.push("{session_id}".into());
    for task in &mut report.tasks[1..] {
        task.status = "pending".into();
        task.session_id = None;
    }
    report.plan.validate().unwrap();
    let workflow_json = serde_json::to_value(&report).unwrap();
    store.record("workflow", &workflow_json, "fixture").unwrap();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    let mut issue = issue(&report);
    issue.issued_at_ms = now;
    issue.expires_at_ms = now + 30_000;
    let directive = cooperative::issue(&mut store, issue, now).unwrap();
    let mut acknowledgment = ack(&directive, AckState::Accepted);
    acknowledgment.reported_at_ms = now;
    let packet = Envelope::Acknowledgment { acknowledgment };
    let address = packet.address();
    let project = format!("agentconductor.run.{}", address.run_id);
    let agent_id = format!(
        "agentconductor.{}",
        workflow::digest(&serde_json::to_vec(address).unwrap())
    );
    let content = serde_json::to_string(&packet).unwrap();
    let (port, server) = daemon(json!({
        "id":"mem_cli_fixture","project":project,"agentId":agent_id,"content":content
    }));
    let envelope = root.join("envelope.json");
    let home = root.join("fixture-home");
    std::fs::create_dir(&home).unwrap();
    std::fs::write(&envelope, &content).unwrap();
    let port = port.to_string();
    let root_arg = root.to_str().unwrap();
    let call = |args: &[&str]| -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_agentconductor"))
            .args(args)
            .env("HOME", &home)
            .env_remove("AGENTMEMORY_SECRET")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap()
    };

    let receipt = call(&["memory-publish", &port, envelope.to_str().unwrap()]);
    assert_eq!(receipt["memory_id"], "mem_cli_fixture");
    assert_eq!(
        receipt["content_hash"],
        workflow::digest(content.as_bytes())
    );
    assert_eq!(
        call(&["memory-read", &port, "mem_cli_fixture"]),
        serde_json::to_value(&packet).unwrap()
    );
    let found = call(&["memory-discover", root_arg, &port]);
    assert_eq!(found[&report.tasks[0].id]["imported"], 1);
    assert!(found[&report.tasks[1].id]["unavailable"].is_string());
    // A repeated exact import rechecks provenance and returns the durable receipt.
    let duplicate = call(&["memory-import", root_arg, &port, "mem_cli_fixture"]);
    assert_eq!(duplicate["applied"], false);
    server.join().unwrap();
    assert_eq!(store.document("workflow").unwrap(), workflow_json);
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn malformed_memory_and_checkpoint_requests_do_not_create_a_run() {
    let (root, store, _) = setup();
    let home = root.join("private-home");
    std::fs::create_dir(&home).unwrap();
    let missing = root.join("no-such-run");
    let packet = root.join("invalid-packet.json");
    std::fs::write(&packet, "{bad json").unwrap();
    for args in [
        vec!["memory-publish", "not-a-port", packet.to_str().unwrap()],
        vec!["memory-read", "not-a-port", "id"],
        vec!["memory-import", missing.to_str().unwrap(), "1", "id"],
        vec![
            "checkpoint-issue",
            missing.to_str().unwrap(),
            packet.to_str().unwrap(),
        ],
        vec![
            "checkpoint-poll",
            missing.to_str().unwrap(),
            packet.to_str().unwrap(),
        ],
        vec![
            "checkpoint-ack",
            missing.to_str().unwrap(),
            packet.to_str().unwrap(),
        ],
        vec![
            "checkpoint-report",
            missing.to_str().unwrap(),
            packet.to_str().unwrap(),
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_agentconductor"))
            .args(&args)
            .env("HOME", &home)
            .env_remove("AGENTMEMORY_SECRET")
            .output()
            .unwrap();
        assert!(!output.status.success(), "accepted {args:?}");
        assert!(!missing.exists());
    }
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}
