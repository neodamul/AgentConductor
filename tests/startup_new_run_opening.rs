//! GitHub #1327: while a new run is starting, the Agent Room must not open the workspace's earlier run.
use agentconductor::{ui::Room, workflow};
use serde_json::{Value, json};
use std::path::Path;
#[path = "support/workflow.rs"]
mod support;
fn call(room: &Room, value: Value) -> Result<Value, String> {
    room.dispatch(value.to_string().as_bytes())
}
#[tokio::test]
async fn a_starting_run_without_its_report_does_not_open_the_earlier_run() {
    let (root, plan) = support::setup("shared");
    let project = root.join("repo");
    let workspace = root.join("desktop");
    let exe = Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let room = Room::startup(&workspace, exe).unwrap();
    let state = call(&room, json!({"kind":"snapshot"})).unwrap();
    call(&room,json!({"kind":"save","revision":state["revision"],"config":{"profiles":plan.agents,"coordinator":"mock","repository":project,"goal":plan.goal,"workspace_mode":"shared","auto_resume":false}})).unwrap();
    let state = call(&room, json!({"kind":"snapshot"})).unwrap();
    call(&room, json!({"kind":"draft","revision":state["revision"]})).unwrap();
    drop(room);
    // The earlier run finished; the new one has been started but has written no report yet.
    let earlier = workspace.join("run-earlier");
    let report = workflow::run(plan, &project, &earlier, 10).await.unwrap();
    assert_eq!(report.state, "waiting_approval", "{:?}", report.error);
    let saved_path = workspace.join("startup.json");
    let mut saved: Value = serde_json::from_slice(&std::fs::read(&saved_path).unwrap()).unwrap();
    saved["last_run"] = json!(earlier);
    saved["proposal"]["phase"] = json!("starting");
    saved["proposal"]["run"] = json!(workspace.join("run-new"));
    std::fs::write(&saved_path, serde_json::to_vec(&saved).unwrap()).unwrap();
    let room = Room::startup(&workspace, exe).unwrap();
    let state = call(&room, json!({"kind":"snapshot"})).unwrap();
    assert_eq!(
        state["run_available"], false,
        "the starting run has no report yet"
    );
    assert!(
        call(&room, json!({"kind":"open_run"})).is_err(),
        "the earlier run must not open in place of the starting one"
    );
}
