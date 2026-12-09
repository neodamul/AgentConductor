#[path = "support/workflow.rs"]
mod support;

use agentconductor::{ui::setup::Startup, workflow};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn call(startup: &Startup, packet: Value) -> Result<Value, String> {
    startup.dispatch(packet.to_string().as_bytes())
}

#[tokio::test]
async fn agent_session_list_stops_a_restricted_run_and_keeps_owned_logs() {
    let (root, mut plan) = support::setup("shared");
    let workspace = root.join("workspace");
    let exe = Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let startup = Startup::open(&workspace, exe).unwrap();
    let run = workspace.join("run-quota");
    plan.agents[0].args = vec!["quota-long".into()];
    plan.tasks.truncate(1);
    let report = workflow::run(plan, &root.join("repo"), &run, 10)
        .await
        .unwrap();
    assert_eq!(report.state, "waiting_availability");
    let rows = call(&startup, json!({"kind":"agent_sessions"})).unwrap();
    let first = &rows["mock"][0];
    assert_eq!(first["run"], "run-quota");
    assert_eq!(first["task"], "one.txt");
    assert_eq!(first["state"], "waiting");
    assert_eq!(first["stoppable"], true);
    assert_eq!(first["cleanable"], false);
    for invalid in ["run-missing", "../run-quota", "run-/quota"] {
        assert!(call(&startup, json!({"kind":"stop_session","run":invalid})).is_err());
    }
    assert!(!run.join("stop.request").exists());
    let stopped = call(&startup, json!({"kind":"stop_session","run":"run-quota"})).unwrap();
    assert_eq!(workflow::load(&run).unwrap().state, "stopped");
    assert_eq!(stopped["mock"][0]["stoppable"], false);
    let logs = report.tasks[0].artifacts.join("process/stdout.jsonl");
    assert!(
        fs::read_to_string(&logs)
            .unwrap()
            .contains("usage_limit_reached")
    );
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn session_cleanup_hides_only_the_selected_finished_session() {
    let (root, mut plan) = support::setup("shared");
    let workspace = root.join("workspace");
    let exe = Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let startup = Startup::open(&workspace, exe).unwrap();
    let run = workspace.join("run-failed");
    plan.agents[0].args = vec!["fail".into()];
    let report = workflow::run(plan, &root.join("repo"), &run, 10)
        .await
        .unwrap();
    assert_eq!(report.state, "failed");
    let rows = call(&startup, json!({"kind":"agent_sessions"})).unwrap();
    assert!(!rows["mock"].as_array().unwrap().is_empty());
    let selected = rows["mock"][0]["task"].as_str().unwrap();
    let task = report.tasks.iter().find(|t| t.id == selected).unwrap();
    assert_eq!(rows["mock"][0]["cleanable"], true);
    let cleaned = call(
        &startup,
        json!({"kind":"clean_sessions","sessions":[["run-failed", selected]]}),
    )
    .unwrap();
    assert!(
        cleaned["mock"]
            .as_array()
            .into_iter()
            .flatten()
            .all(|row| row["task"] != selected)
    );
    assert!(task.artifacts.join("process/stdout.jsonl").is_file());
    assert_eq!(workflow::load(&run).unwrap().state, "failed");
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}
