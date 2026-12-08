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
