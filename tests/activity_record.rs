//! GitHub #100 (DD-169): the task-activity record carries the current tool.
use agentconductor::protocol::{Event, EventKind};
use agentconductor::state::Store;
use serde_json::json;

fn event(seq: u64, payload: serde_json::Value) -> Event {
    Event {
        seq,
        raw_offset: 0,
        session_id: None,
        kind: EventKind::Progress,
        payload,
    }
}

#[test]
fn a_tool_start_is_recorded_and_its_result_clears_it() {
    let dir = std::env::temp_dir().join(format!("ac-activity-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut store = Store::open(dir.join("state.sqlite")).unwrap();
    let start = event(
        1,
        json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":"a","name":"Bash"}]}}),
    );
    store.append_task_events("t", 1, &[start]).unwrap();
    let doc = store
        .optional_document("task_activity/t/1")
        .unwrap()
        .unwrap();
    assert_eq!(doc["tool"]["name"], "Bash");
    assert!(doc["tool"]["since_ms"].as_u64().unwrap() > 0);
    assert_eq!(doc["seq"], 1);

    let text = event(
        2,
        json!({"type":"assistant","message":{"content":[{"type":"text","text":"still"}]}}),
    );
    store.append_task_events("t", 1, &[text]).unwrap();
    let doc = store
        .optional_document("task_activity/t/1")
        .unwrap()
        .unwrap();
    assert_eq!(
        doc["tool"]["name"], "Bash",
        "other output keeps the running tool"
    );

    let end = event(
        3,
        json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"a"}]}}),
    );
    store.append_task_events("t", 1, &[end]).unwrap();
    let doc = store
        .optional_document("task_activity/t/1")
        .unwrap()
        .unwrap();
    assert!(doc["tool"].is_null());
    assert_eq!(doc["seq"], 3);
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}

/// GitHub #732: a stored task event comes back with the time it was read, and replaying it is still accepted.
#[test]
fn task_events_carry_the_time_they_were_read() {
    let dir = std::env::temp_dir().join(format!("ac-event-time-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut store = Store::open(dir.join("state.sqlite")).unwrap();
    let e = event(1, json!({"type":"text","part":{"text":"hi"}}));
    store
        .append_task_events("t", 1, std::slice::from_ref(&e))
        .unwrap();
    store.append_task_events("t", 1, &[e]).unwrap();
    let events = store.task_events("t", 1).unwrap();
    assert_eq!(events.len(), 1);
    assert!(events[0]["at"].as_i64().unwrap() > 1_700_000_000_000);
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn conflicting_or_overflowing_event_batches_roll_back_atomically() {
    let mut store = Store::open(":memory:").unwrap();
    store
        .append_task_events("task", 1, &[event(1, json!({"text":"original"}))])
        .unwrap();
    let original = store.task_events("task", 1).unwrap();
    let before = store.document("task_activity/task/1").unwrap();
    assert!(
        store
            .append_task_events(
                "task",
                1,
                &[
                    event(2, json!({"text":"must roll back"})),
                    event(1, json!({"text":"altered"})),
                ]
            )
            .is_err()
    );
    assert_eq!(store.task_events("task", 1).unwrap(), original);
    assert_eq!(store.document("task_activity/task/1").unwrap(), before);

    for (task, attempt, sequence) in [
        ("", 1, 1),
        ("task", 0, 1),
        ("task", u64::MAX, 1),
        ("task", 1, u64::MAX),
    ] {
        assert!(
            store
                .append_task_events(task, attempt, &[event(sequence, json!({}))])
                .is_err()
        );
    }
    assert!(store.task_events("task", u64::MAX).is_err());
    assert_eq!(store.task_events("task", 1).unwrap(), original);
}
