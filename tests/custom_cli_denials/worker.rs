use super::support;
use agentconductor::workflow;
use serde_json::json;

async fn run_with(script: &str, extra: serde_json::Value) -> workflow::Report {
    let one = json!([{"id":"one.txt","agent":"custom-cli","prompt":"p","paths":["one.txt"],"test_command":["true"]}]);
    run_tasks(script, extra, one, false).await
}

async fn run_tasks(
    script: &str,
    extra: serde_json::Value,
    tasks: serde_json::Value,
    resume: bool,
) -> workflow::Report {
    let (root, _) = support::setup("shared");
    // Shells are refused as agent executables, so the stand-in CLI is a script file; it reads its input first, since a CLI that exits before the prompt is written would fail the run with a broken pipe.
    let cli = root.join("fake-cli");
    std::fs::write(&cli, format!("#!/bin/sh\ncat >/dev/null\n{script}\n")).unwrap();
    std::fs::set_permissions(&cli, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let mut agent = json!({"id":"custom-cli","executable":cli,"args":["run"],"parser":"custom",
            "permission_mode":"operator_auto_approve"});
    agent
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let plan = json!({"goal":"one file","workspace_mode":"shared","agents":[agent],"tasks":tasks});
    let report = workflow::run(
        serde_json::from_value(plan).unwrap(),
        &root.join("repo"),
        &root.join("run"),
        5,
    )
    .await
    .unwrap();
    let report = if resume {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        workflow::resume_due(&root.join("run"), now, 5)
            .await
            .unwrap()
    } else {
        report
    };
    std::fs::remove_dir_all(root).unwrap();
    report
}

#[tokio::test]
async fn plain_text_output_fails_with_what_the_cli_printed() {
    let report = run_with(
        "echo 'Permission denied by non-interactive policy'; echo 'stderr note' >&2",
        json!({}),
    )
    .await;
    let error = report.tasks[0].error.clone().unwrap_or_default();
    assert_eq!(report.tasks[0].status, "failed", "{error}");
    assert!(
        error.contains("Permission denied by non-interactive policy"),
        "{error}"
    );
    assert!(
        error.contains("stderr note"),
        "stderr is shown apart: {error}"
    );
}

#[tokio::test]
async fn a_declared_denial_fails_a_run_that_exited_zero_with_a_result() {
    let script = r#"echo '{"type":"tool","name":"bash","status":"error","message":"Permission denied by non-interactive policy"}'; echo '{"type":"result"}'"#;
    let denial = json!({"denial_condition":{"event_type":"tool","pointer":"/status","equals":"error","tool_pointer":"/name","message_pointer":"/message"}});
    let report = run_with(script, denial).await;
    let error = report.tasks[0].error.clone().unwrap_or_default();
    // GitHub #341 item 3: a matched denial is its own task state, not a plain failure.
    assert_eq!(report.tasks[0].status, "permission_denied", "{error}");
    assert!(error.starts_with("permission denied: tool bash"), "{error}");
    assert!(error.contains("non-interactive policy"), "{error}");
    // Without the declaration the same output reads as a success, which is what the condition is for.
    let report = run_with(script, json!({})).await;
    assert_eq!(
        report.tasks[0].status, "completed",
        "{:?}",
        report.tasks[0].error
    );
}

#[tokio::test]
async fn a_denied_task_blocks_the_run_and_its_dependents_without_a_repair_round() {
    let script = r#"echo '{"type":"tool","name":"bash","status":"error","message":"Permission denied by non-interactive policy"}'; echo '{"type":"result"}'"#;
    let denial = json!({"denial_condition":{"event_type":"tool","pointer":"/status","equals":"error","tool_pointer":"/name","message_pointer":"/message"}});
    let tasks = json!([
        {"id":"one.txt","agent":"custom-cli","prompt":"p","paths":["one.txt"],"test_command":["true"]},
        {"id":"two.txt","agent":"custom-cli","prompt":"p","paths":["two.txt"],"test_command":["true"],"depends_on":["one.txt"]}
    ]);
    let report = run_tasks(script, denial.clone(), tasks.clone(), false).await;
    assert_eq!(report.tasks[0].status, "permission_denied");
    assert_eq!(
        report.tasks[1].status, "blocked",
        "a dependent waits for the denied task"
    );
    // A person changes the CLI's configuration or reassigns the task; the coordinator cannot fix a denial.
    assert_eq!(report.state, "blocked");
    assert!(
        report
            .error
            .as_deref()
            .unwrap_or_default()
            .starts_with("permission denied: tool bash"),
        "{:?}",
        report.error
    );
    assert!(!workflow::repairable(&report));
    // Resume retries the denied task (after the CLI's configuration was changed) instead of refusing.
    let resumed = run_tasks(script, denial, tasks, true).await;
    assert_eq!(resumed.tasks[0].attempt, report.tasks[0].attempt + 1);
    assert_eq!(resumed.tasks[0].status, "permission_denied");
}

#[tokio::test]
async fn text_mode_with_a_result_event_completes_and_without_one_fails() {
    let text = json!({"on_invalid_json":"text"});
    let ok = run_with(
        "echo 'warming up'; echo '{\"type\":\"result\"}'",
        text.clone(),
    )
    .await;
    assert_eq!(ok.tasks[0].status, "completed", "{:?}", ok.tasks[0].error);
    let none = run_with("echo 'warming up'", text.clone()).await;
    assert_eq!(none.tasks[0].status, "failed");
    let refused = run_with(
        "echo 'Permission denied by policy'; echo '{\"type\":\"result\"}'",
        text,
    )
    .await;
    let error = refused.tasks[0].error.clone().unwrap_or_default();
    assert_eq!(refused.tasks[0].status, "failed");
    assert!(error.contains("check the CLI configuration"), "{error}");
}
