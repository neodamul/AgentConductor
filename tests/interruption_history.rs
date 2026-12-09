//! R-120 / DD-129 (GitHub #385): the run screen states how often the run was interrupted and
//! recovered. Each recovery is listed once, with its latest outcome, oldest first.
use agentconductor::{state::Store, workflow};
use serde_json::json;

#[test]
fn each_recovery_is_listed_once_with_its_latest_outcome() {
    let dir = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    std::fs::create_dir(&dir).unwrap();
    let mut store = Store::open(dir.join("state.sqlite")).unwrap();
    let record = |store: &mut Store, value: serde_json::Value| {
        store.record("auto_recovery", &value, "test").unwrap();
    };
    assert!(workflow::interruptions(&store).unwrap().is_empty());
    record(
        &mut store,
        json!({"status":"resume_pending","recovered":true,"observed_at_ms":1000}),
    );
    record(
        &mut store,
        json!({"status":"resumed","recovered":true,"observed_at_ms":1000}),
    );
    // A stopped run checked again without a lost coordinator is not an interruption.
    record(
        &mut store,
        json!({"status":"recovered","recovered":false,"observed_at_ms":1500}),
    );
    record(
        &mut store,
        json!({"status":"retry_limit","recovered":true,"observed_at_ms":2000}),
    );
    assert_eq!(
        workflow::interruptions(&store).unwrap(),
        [
            json!({"at":1000,"status":"resumed"}),
            json!({"at":2000,"status":"retry_limit"})
        ]
    );
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[path = "support/workflow.rs"]
mod support;

#[cfg(unix)]
#[tokio::test]
async fn the_run_snapshot_carries_the_interruptions() {
    let (root, plan) = support::setup("shared");
    let run = root.join("run");
    workflow::run(plan, &root.join("repo"), &run, 5)
        .await
        .unwrap();
    Store::open(run.join("state.sqlite"))
        .unwrap()
        .record(
            "auto_recovery",
            &json!({"status":"resumed","recovered":true,"observed_at_ms":1000}),
            "test",
        )
        .unwrap();
    let room = agentconductor::ui::Room::open(
        &run,
        std::path::Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    let snapshot = room.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    assert_eq!(
        snapshot["interruptions"],
        json!([{"at":1000,"status":"resumed"}])
    );
    drop(room);
    let _ = std::fs::remove_dir_all(root);
}

#[cfg(unix)]
#[tokio::test]
async fn bounded_recovery_checks_run_ownership_and_respects_an_explicit_stop() {
    let (root, plan) = support::setup("shared");
    let project = root.join("repo");
    let run = root.join("run");
    workflow::run(plan, &project, &run, 5).await.unwrap();
    let mut store = Store::open(run.join("state.sqlite")).unwrap();
    let mut report = serde_json::to_value(workflow::load(&run).unwrap()).unwrap();
    report["state"] = "running".into();
    store.record("workflow", &report, "fixture").unwrap();
    let owner = agentconductor::leases::Lease::acquire(&run.join("coordinator.lock")).unwrap();
    let blocked = workflow::automatic_recover(&run, true).unwrap();
    assert!(!blocked.resume && blocked.reason.is_some());
    assert_eq!(workflow::load(&run).unwrap().state, "running");
    drop(owner);

    let first = workflow::automatic_recover(&run, true).unwrap();
    assert!(first.recovered && first.resume);
    assert_eq!(first.attempts, 1);
    assert_eq!(workflow::load(&run).unwrap().state, "stopped");
    assert!(store.document("approval").unwrap().is_null());
    workflow::automatic_resume_result(&run, false, Some("worker unavailable")).unwrap();
    let retry = workflow::automatic_recover(&run, true).unwrap();
    assert!(!retry.recovered && retry.resume);
    assert_eq!(retry.attempts, 2);
    let limit = workflow::automatic_recover(&run, true).unwrap();
    assert!(!limit.resume);
    assert_eq!(
        store.document("auto_recovery").unwrap()["status"],
        "retry_limit"
    );

    let stopped = workflow::load(&run).unwrap();
    store
        .record(
            "auto_recovery",
            &json!({"status":"resume_pending","revision":workflow::revision(&stopped).unwrap()}),
            "a claim retained before the user clicked Stop",
        )
        .unwrap();
    workflow::stop(&run, "operator requested stop").unwrap();
    assert!(!workflow::automatic_recover(&run, true).unwrap().resume);

    assert!(workflow::auto_resume_enabled(&run));
    workflow::set_auto_resume(&run, false).unwrap();
    assert!(!workflow::auto_resume_enabled(&run));
    workflow::set_auto_resume(&run, true).unwrap();
    assert!(workflow::auto_resume_enabled(&run));
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}
