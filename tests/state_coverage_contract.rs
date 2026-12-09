use agentconductor::state::{Status, Store};
use serde_json::json;

#[test]
fn immutable_receipts_and_filtered_audit_preserve_order_and_reject_changes() {
    let mut db = Store::open(":memory:").unwrap();
    assert!(db.record_once("first", &json!({"v":1}), "one").unwrap());
    assert!(!db.record_once("first", &json!({"v":1}), "one").unwrap());
    assert!(
        db.record_once("first", &json!({"v":2}), "different")
            .is_err()
    );
    db.record("other", &json!({"v":2}), "two").unwrap();
    db.record("first", &json!({"v":3}), "three").unwrap();
    assert_eq!(db.document("first").unwrap(), json!({"v":3}));
    assert_eq!(
        db.audit("first", 10).unwrap(),
        [json!({"v":1}), json!({"v":3})]
    );
    assert_eq!(db.audit("first", 1).unwrap(), [json!({"v":3})]);
    let records = db.audit_of(&["first", "other"], 2).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["summary"], "two");
    assert_eq!(records[1]["summary"], "three");
    assert_eq!(db.count_events(&["first"]).unwrap(), 2);
    assert_eq!(db.count_events(&[]).unwrap(), 0);
}

#[test]
fn read_only_snapshot_cannot_create_or_modify_a_workflow() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    std::fs::create_dir(&root).unwrap();
    let path = root.join("state.sqlite");
    assert!(Store::read_only_snapshot(&path).is_err());
    let mut store = Store::open(&path).unwrap();
    store.create("run").unwrap();
    store
        .record("workflow", &json!({"state":"prepared"}), "fixture")
        .unwrap();
    let mut snapshot = Store::read_only_snapshot(&path).unwrap();
    assert_eq!(snapshot.status("run").unwrap(), Status::Prepared);
    assert!(snapshot.transition("run", Status::Ready).is_err());
    assert!(
        snapshot
            .record("workflow", &json!({"state":"changed"}), "bad")
            .is_err()
    );
    drop(snapshot);
    assert_eq!(store.document("workflow").unwrap()["state"], "prepared");
    assert_eq!(store.status("run").unwrap(), Status::Prepared);
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn memory_outbox_batches_are_ordered_and_delivery_never_discards_unseen_items() {
    let mut db = Store::open(":memory:").unwrap();
    for n in 0..130 {
        db.record(
            &format!("event-{n}"),
            &json!({"number":n}),
            &format!("observation {n}"),
        )
        .unwrap();
    }
    let first = db.pending_memory().unwrap();
    assert_eq!(first.len(), 128);
    assert_eq!(first.first().unwrap().1, "observation 0");
    assert_eq!(first.last().unwrap().1, "observation 127");
    for (id, _) in first {
        db.memory_delivered(id).unwrap();
    }
    let remaining = db.pending_memory().unwrap();
    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0].1, "observation 128");
    assert_eq!(remaining[1].1, "observation 129");
    assert!(db.memory_delivered(i64::MAX).is_err());
    assert!(db.recall("   ").unwrap().is_empty());
    assert!(!db.recall("observation 129").unwrap().is_empty());
}

#[test]
fn corrupted_persisted_json_is_reported_without_fabricating_audit_evidence() {
    let root = std::env::temp_dir().join(format!(
        "ac-state-corruption-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("state.sqlite");
    let mut store = Store::open(&path).unwrap();
    store
        .record("evidence", &json!({"safe":true}), "audit summary")
        .unwrap();
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute(
        "UPDATE documents SET value = ?1 WHERE key = ?2",
        ["{broken", "evidence"],
    )
    .unwrap();
    raw.execute(
        "UPDATE audit SET payload = ?1 WHERE event = ?2",
        ["{broken", "evidence"],
    )
    .unwrap();
    assert!(store.document("evidence").is_err());
    assert!(store.optional_document("evidence").is_err());
    assert!(store.audit("evidence", 10).is_err());
    let history = store.history(10).unwrap();
    assert_eq!(history.len(), 1);
    assert!(history[0]["payload"].is_null());
    assert_eq!(history[0]["summary"], "audit summary");
    assert!(store.audit_of(&["evidence"], 10).unwrap()[0]["payload"].is_null());
    assert_eq!(store.count_events(&["evidence"]).unwrap(), 1);
    drop((raw, store));
    std::fs::remove_dir_all(root).unwrap();
}
