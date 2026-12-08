//! GitHub #1232: a call the CLI refused for permission reasons becomes an Allow once / Deny request.
#![cfg(unix)]
use agentconductor::{adapters, protocol::Provider, workflow};
use serde_json::json;
use std::{path::Path, process::Command};
#[path = "support/workflow.rs"]
mod support;

fn cli(dir: &Path, args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_agentconductor"))
        .env("AGENTCONDUCTOR_TOOL_DECISION_WAIT_SECS", "0")
        .arg(args[0])
        .arg(dir)
        .args(&args[1..])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn refused_run() -> (std::path::PathBuf, std::path::PathBuf, String) {
    let (root, mut plan) = support::setup("shared");
    let executable = root.join("claude");
    assert!(
        Command::new("rustc")
            .args(["tests/support/claude_policy_agent.rs", "-o"])
            .arg(&executable)
            .status()
            .unwrap()
            .success()
    );
    let capture = root.join("args.txt");
    plan.agents = vec![serde_json::from_value(json!({"id":"policy","parser":"claude","executable":executable,
        "args":adapters::full_access_args(Provider::Claude).unwrap(),"permission_mode":"full_access",
        "environment":{"AC_POLICY_MODE":"human-denied","AC_POLICY_CAPTURE":capture}})).unwrap()];
    plan.tasks.truncate(1);
    plan.tasks[0].agent = "policy".into();
    plan.tasks[0].test_command = vec![executable.to_str().unwrap().into(), "test".into()];
    let path = root.join("plan.json");
    std::fs::write(&path, serde_json::to_vec(&plan).unwrap()).unwrap();
    let digest = workflow::digest(&serde_json::to_vec(&plan).unwrap());
    let dir = root.join("run");
    let output = Command::new(env!("CARGO_BIN_EXE_agentconductor"))
        .env("AGENTCONDUCTOR_TOOL_DECISION_WAIT_SECS", "0")
        .args([
            "run",
            path.to_str().unwrap(),
            root.join("repo").to_str().unwrap(),
            dir.to_str().unwrap(),
            &digest,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report = workflow::load(&dir).unwrap();
    assert_eq!(
        report.tasks[0].status, "waiting_approval",
        "{:?}",
        report.tasks[0].error
    );
    let id = report.tasks[0]
        .tool_request
        .clone()
        .expect("the refused call is a pending request");
    let receipt = agentconductor::gates::Ledger::open(&dir.join("state.sqlite"))
        .unwrap()
        .receipt(&id)
        .unwrap()
        .unwrap();
    assert_eq!(receipt.status, "pending");
    assert_eq!(receipt.request.tool, "Bash");
    assert_eq!(
        receipt.request.input,
        json!({"command":"curl https://example.invalid"})
    );
    (root, dir, id)
}

#[test]
fn deny_keeps_the_refusal_with_resume_and_reassign() {
    let (root, dir, id) = refused_run();
    cli(&dir, &["tool-reject", &id]);
    let report = workflow::load(&dir).unwrap();
    assert_eq!(report.state, "blocked");
    assert_eq!(report.tasks[0].status, "permission_denied");
    assert!(
        report.tasks[0].tool_request.is_none(),
        "Resume retries as before"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn allow_runs_the_task_through_the_guarded_callback_without_changing_the_profile() {
    let (root, dir, id) = refused_run();
    cli(&dir, &["tool-approve", &id]);
    cli(&dir, &["resume-due"]);
    let args = std::fs::read_to_string(root.join("args.txt")).unwrap();
    assert!(args.contains("--permission-prompts"), "{args}");
    assert!(!args.contains("bypassPermissions"), "{args}");
    let report = workflow::load(&dir).unwrap();
    assert_eq!(
        report.plan.agents[0].permission_mode, "full_access",
        "the pinned profile is unchanged"
    );
    std::fs::remove_dir_all(root).unwrap();
}
