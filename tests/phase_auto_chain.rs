//! #1130: drive the planning checkbox, first execution, and next Phase through Startup.
use agentconductor::{state::Store, ui::setup::Startup, workflow};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
#[path = "support/workflow.rs"]
mod support;

fn snapshot(ui: &Startup) -> Value {
    ui.dispatch(br#"{"kind":"snapshot"}"#).unwrap()
}

fn action(ui: &Startup, mut request: Value) -> Value {
    request["revision"] = snapshot(ui)["revision"].clone();
    ui.dispatch(request.to_string().as_bytes()).unwrap()
}

fn wait(ui: &Startup, accept: impl Fn(&Value) -> bool) -> Value {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let state = snapshot(ui);
        if accept(&state) {
            return state;
        }
        assert!(
            Instant::now() < deadline,
            "job={}; phase={}; run={}",
            state["job"],
            state["proposal"]["slug_phase"],
            state["run_state"]
        );
        std::thread::sleep(Duration::from_millis(30));
    }
}

fn start(auto_merge: bool, failing_test: bool) -> (PathBuf, Startup, PathBuf) {
    let (root, plan) = support::setup("shared");
    let mut planner = plan.agents[0].clone();
    planner.id = "planner".into();
    planner.args = vec!["plan-phases".into()];
    let ui = Startup::open(
        &root.join("desktop"),
        Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    action(
        &ui,
        json!({"kind":"save","config":{
            "name":"Automatic Phase review","profiles":[plan.agents[0],planner],
            "goal":"Implement the files in two Phases","repository":root.join("repo"),
            "coordinator":"planner","auto_merge":false,"workspace_mode":"shared"
        }}),
    );
    action(
        &ui,
        json!({"kind":"prepare","slug":"automatic_phase_review"}),
    );
    let ready = wait(&ui, |s| s["proposal"]["phase"] == "ready");
    assert_eq!(ready["proposal"]["slug_phase"], "01-core");
    action(&ui, json!({"kind":"save_auto_merge","enabled":auto_merge}));
    if failing_test {
        let mut tasks = ready["proposal"]["plan"]["tasks"].clone();
        tasks[0]["test_command"] = json!(["git", "agentconductor-test-does-not-exist"]);
        action(
            &ui,
            json!({"kind":"edit","tasks":tasks,"workspace_mode":"shared"}),
        );
    }
    let accepted = action(
        &ui,
        json!({"kind":"start","digest":snapshot(&ui)["proposal"]["digest"]}),
    );
    let run = PathBuf::from(accepted["run"].as_str().unwrap());
    (root, ui, run)
}

#[test]
fn first_phase_automatically_merges_and_next_phase_is_ready() {
    let (root, ui, run) = start(true, false);
    wait(&ui, |s| {
        s["proposal"]["slug_phase"] == "02-docs" && s["proposal"]["phase"] == "ready"
    });
    let report = workflow::load(&run).unwrap();
    assert_eq!(report.state, "completed");
    let store = Store::open(run.join("state.sqlite")).unwrap();
    assert_eq!(store.document("approval").unwrap()["automatic"], true);
    let timeline = store.audit_of(&["phase_automation"], 10).unwrap();
    assert!(
        timeline
            .iter()
            .any(|event| event["payload"]["step"] == "merged")
    );
    assert!(
        timeline
            .iter()
            .any(|event| event["payload"]["step"] == "planning_next")
    );
    drop(store);
    drop(ui);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disabled_auto_merge_keeps_human_approval() {
    let (root, ui, run) = start(false, false);
    let state = wait(&ui, |s| {
        s["run_state"] == "waiting_approval" && s["job"]["state"] != "running"
    });
    assert_eq!(state["proposal"]["slug_phase"], "01-core");
    assert!(workflow::merge(&run).is_err());
    let store = Store::open(run.join("state.sqlite")).unwrap();
    assert!(
        store
            .audit_of(&["phase_automation"], 10)
            .unwrap()
            .is_empty()
    );
    drop(store);
    drop(ui);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_verification_stops_automatic_merge_and_records_why() {
    let (root, ui, run) = start(true, true);
    let state = wait(&ui, |s| {
        s["run_state"] == "failed" && s["job"]["state"] != "running"
    });
    assert_eq!(state["proposal"]["slug_phase"], "01-core");
    let store = Store::open(run.join("state.sqlite")).unwrap();
    assert!(store.document("approval").is_err());
    let events = store.audit_of(&["phase_automation"], 10).unwrap();
    assert!(events.iter().any(|event| {
        event["payload"]["step"] == "paused"
            && event["payload"]["reason"]
                .as_str()
                .is_some_and(|reason| !reason.is_empty())
    }));
    let room =
        agentconductor::ui::Room::open(&run, Path::new(env!("CARGO_BIN_EXE_agentconductor")))
            .unwrap();
    let snapshot = room
        .dispatch(br#"{"kind":"snapshot","room":true}"#)
        .unwrap();
    assert_eq!(snapshot["phase_automation_pause"]["step"], "paused");
    drop(room);
    drop(store);
    drop(ui);
    std::fs::remove_dir_all(root).unwrap();
}
