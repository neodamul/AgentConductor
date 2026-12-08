use agentconductor::state::{Status, Store};

#[test]
fn normalized_attempts_are_idempotent_and_do_not_transmit_raw_messages_to_memory() {
    use agentconductor::protocol::{Decoder, Provider};
    let mut db = Store::open(":memory:").unwrap();
    let events = Decoder::new(Provider::Custom, 1024)
        .push(b"{\"type\":\"progress\",\"text\":\"private-provider-content\"}\n")
        .unwrap();
    db.append_task_events("task", 1, &events).unwrap();
    let outbox = db.pending_memory().unwrap();
    db.append_task_events("task", 1, &events).unwrap();
    assert_eq!(db.pending_memory().unwrap(), outbox);
    assert_eq!(db.task_events("task", 1).unwrap().len(), 1);
    assert!(!outbox[0].1.contains("private-provider-content"));
    assert!(db.recall("private-provider-content").unwrap().is_empty());
    db.append_task_events("task", 2, &events).unwrap();
    assert_eq!(db.task_events("task", 2).unwrap().len(), 1);
    let mut changed = events;
    changed[0].payload["text"] = serde_json::json!("altered");
    assert!(db.append_task_events("task", 1, &changed).is_err());
}

#[test]
fn progress_queries_bound_large_payloads_without_changing_persisted_evidence() {
    use agentconductor::protocol::{Decoder, Provider};
    let mut db = Store::open(":memory:").unwrap();
    let mut line =
        serde_json::to_vec(&serde_json::json!({"type":"progress","text":"x".repeat(400_000)}))
            .unwrap();
    let mut decoder = Decoder::new(Provider::Custom, 1024 * 1024);
    line.push(b'\n');
    for _ in 0..4 {
        let events = decoder.push(&line).unwrap();
        db.append_task_events("task", 1, &events).unwrap();
    }
    let values = db.task_events("task", 1).unwrap();
    assert_eq!(values.len(), 2);
    assert_eq!(values[0]["seq"], 2);
    assert_eq!(values[1]["seq"], 3);
}

#[test]
fn transitions_are_audited_and_invalid_completion_is_rejected() {
    let mut db = Store::open(":memory:").unwrap();
    db.create("a").unwrap();
    assert!(db.transition("a", Status::Completed).is_err());
    for next in [
        Status::Ready,
        Status::Starting,
        Status::Running,
        Status::Completed,
    ] {
        db.transition("a", next).unwrap();
        assert_eq!(db.status("a").unwrap(), next);
    }
    assert_eq!(db.events("a").unwrap().len(), 4);
    assert!(db.transition("a", Status::Running).is_err());
}

#[test]
fn stop_requires_a_termination_transition_before_resume() {
    let mut db = Store::open(":memory:").unwrap();
    db.create("a").unwrap();
    for next in [
        Status::Ready,
        Status::Starting,
        Status::Running,
        Status::Stopping,
        Status::Stopped,
        Status::Ready,
    ] {
        db.transition("a", next).unwrap();
    }
    assert_eq!(db.status("a").unwrap(), Status::Ready);
}

#[test]
fn replayed_events_are_idempotent_and_unknown_runs_are_rejected() {
    let db = Store::open(":memory:").unwrap();
    db.create("a").unwrap();
    assert!(db.append("a", 10, "progress", "{}").unwrap());
    assert!(!db.append("a", 10, "progress", "{}").unwrap());
    assert!(db.append("missing", 10, "progress", "{}").is_err());
}

#[test]
fn state_survives_reopening_database() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("ac-state-{}-{stamp}.sqlite", std::process::id()));
    {
        let mut db = Store::open(&path).unwrap();
        db.create("persist").unwrap();
        db.transition("persist", Status::Ready).unwrap();
    }
    let db = Store::open(&path).unwrap();
    assert_eq!(db.status("persist").unwrap(), Status::Ready);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn new_audit_rows_have_a_stable_arrival_time_after_reopening() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("ac-audit-{}-{stamp}.sqlite", std::process::id()));
    let mut db = Store::open(&path).unwrap();
    db.record("handoff", &serde_json::json!({"task":"task"}), "handoff")
        .unwrap();
    let history = db.history(1).unwrap();
    let at = history[0]["at"].as_u64().expect("audit timestamp");
    assert!(at > 1_700_000_000_000);
    drop(db);
    let db = Store::open(&path).unwrap();
    assert_eq!(db.audit_of(&["handoff"], 1).unwrap()[0]["at"], at);
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn workflow_error_reports_are_historical_without_repeating_unchanged_snapshots() {
    let mut db = Store::open(":memory:").unwrap();
    for (attempt, error) in [
        (1, "first failure"),
        (1, "first failure"),
        (2, "second failure"),
    ] {
        db.record_workflow(
            &serde_json::json!({"tasks":[{"id":"task","attempt":attempt,"error":error}]}),
            "workflow",
        )
        .unwrap();
    }
    let reports = db.audit_of(&["coordinator_report"], 10).unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0]["payload"]["text"], "first failure");
    assert_eq!(reports[1]["payload"]["text"], "second failure");
    assert!(reports.iter().all(|report| report["at"].is_number()));
    assert!(
        db.pending_memory()
            .unwrap()
            .iter()
            .all(|(_, summary)| !summary.contains("failure"))
    );
}

#[test]
fn older_audit_rows_keep_unknown_arrival_times_after_migration() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "ac-old-audit-{}-{stamp}.sqlite",
        std::process::id()
    ));
    let old = rusqlite::Connection::open(&path).unwrap();
    old.execute_batch(
        "CREATE TABLE audit(seq INTEGER PRIMARY KEY AUTOINCREMENT,event TEXT NOT NULL,payload TEXT NOT NULL);
         INSERT INTO audit(event,payload) VALUES('handoff','{}');",
    ).unwrap();
    drop(old);
    let mut db = Store::open(&path).unwrap();
    db.record("handoff", &serde_json::json!({}), "new handoff")
        .unwrap();
    let history = db.history(2).unwrap();
    assert!(history[0]["at"].is_null());
    assert!(history[1]["at"].is_number());
    drop(db);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn task_usage_sums_results_per_attempt_and_falls_back_to_the_last_report() {
    use agentconductor::protocol::{Decoder, Provider};
    let mut db = Store::open(":memory:").unwrap();
    let claude = Decoder::new(Provider::Claude, 1 << 16)
        .push(b"{\"type\":\"assistant\",\"message\":{\"usage\":{\"input_tokens\":10,\"output_tokens\":2}}}\n{\"type\":\"result\",\"usage\":{\"input_tokens\":100,\"output_tokens\":20}}\n")
        .unwrap();
    db.append_task_events("task-1", 1, &claude).unwrap();
    let partial = Decoder::new(Provider::Claude, 1 << 16)
        .push(b"{\"type\":\"assistant\",\"message\":{\"usage\":{\"input_tokens\":7,\"output_tokens\":3}}}\n{\"type\":\"assistant\",\"message\":{\"usage\":{\"input_tokens\":9,\"output_tokens\":4}}}\n")
        .unwrap();
    db.append_task_events("task-1", 2, &partial).unwrap();
    let codex = Decoder::new(Provider::Codex, 1 << 16)
        .push(b"{\"type\":\"turn.completed\",\"usage\":{\"input_tokens\":5,\"output_tokens\":1}}\n{\"type\":\"turn.completed\",\"usage\":{\"input_tokens\":6,\"output_tokens\":2}}\n")
        .unwrap();
    db.append_task_events("task-1", 3, &codex).unwrap();
    assert_eq!(db.task_usage("task-1").unwrap(), Some((120, 27)));
    assert_eq!(db.task_usage("task-2").unwrap(), None);
}

#[test]
fn a_rejected_event_batch_rolls_back_usage_tool_state_and_outbox() {
    use agentconductor::protocol::{Event, EventKind};
    use serde_json::json;

    let mut db = Store::open(":memory:").unwrap();
    let event = |seq, payload| Event {
        seq,
        raw_offset: 0,
        session_id: None,
        kind: EventKind::Tool,
        payload,
    };
    let start = || {
        event(
            2,
            json!({"type":"item.started","item":{"type":"command_execution","command":"  cargo    test  "}}),
        )
    };
    let end = || {
        event(
            3,
            json!({"type":"item.completed","item":{"type":"command_execution"}}),
        )
    };
    for (id, attempt, sequence) in [
        ("", 1, 1),
        ("work", 0, 1),
        ("work", u64::MAX, 1),
        ("work", 1, u64::MAX),
    ] {
        assert!(
            db.append_task_events(id, attempt, &[event(sequence, json!({}))])
                .is_err()
        );
    }
    assert!(db.pending_memory().unwrap().is_empty());

    db.append_task_events("work", 1, &[start()]).unwrap();
    let key = "task_activity/work/1";
    let running = db.document(key).unwrap();
    assert_eq!(running["tool"]["name"], "cargo test");
    assert!(running["tool"]["since_ms"].is_u64());
    let before = db.pending_memory().unwrap();
    assert!(
        db.append_task_events(
            "work",
            1,
            &[
                end(),
                event(2, json!({"type":"result","usage":{"input_tokens":42}}))
            ],
        )
        .unwrap_err()
        .contains("evidence changed")
    );
    assert_eq!(db.pending_memory().unwrap(), before);
    assert_eq!(db.document(key).unwrap(), running);
    assert_eq!(db.task_events("work", 1).unwrap().len(), 1);
    assert_eq!(db.task_usage("work").unwrap(), None);

    db.append_task_events("work", 1, &[end()]).unwrap();
    assert!(db.document(key).unwrap()["tool"].is_null());
    assert_eq!(db.task_events("work", 1).unwrap()[1]["seq"], 3);
    assert!(db.history(10).unwrap().is_empty());
    assert_eq!(db.count_events(&["intermediate"]).unwrap(), 2);
}
