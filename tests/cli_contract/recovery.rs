use super::*;
use agentconductor::{state::Store, workflow};

#[tokio::test]
async fn a_restricted_cli_task_can_be_scheduled_reassigned_and_resumed_without_an_old_session() {
    let (root, mut plan) = support::setup("worktree");
    let mut fallback = plan.agents[0].clone();
    fallback.id = "alternate".into();
    fallback.quota_group = Some("alternate-account".into());
    fallback.executable = if cfg!(windows) { "python" } else { "python3" }.into();
    fallback.args = vec![
        "-c".into(),
        r#"
import json, pathlib, sys
goal = sys.stdin.read().split('\n# Task\n\n', 1)[1]
path = goal.splitlines()[0].strip()
assert path in ('one.txt', 'two.txt', 'three.txt')
assert sys.argv[1] == 'local-model'
print(json.dumps({'type': 'session', 'session_id': 'alternate-' + path}))
pathlib.Path(path).write_text('implemented\n')
print(json.dumps({'type': 'result', 'payload': {'summary': 'done'}}))
"#
        .into(),
        "{model}".into(),
    ];
    fallback.catalog = Some(
        serde_json::from_value(serde_json::json!({
            "models":["local-model"], "source":"fixture", "queried_at":1,"cli_version":"fixture"
        }))
        .unwrap(),
    );
    plan.agents[0].args = vec!["quota-long".into()];
    plan.agents.push(fallback);
    for task in &mut plan.tasks[1..] {
        task.agent = "alternate".into();
        task.model = Some("local-model".into());
    }
    let run = root.join("run");
    let waiting = workflow::run(plan, &root.join("repo"), &run, 5)
        .await
        .unwrap();
    assert_eq!(waiting.state, "waiting_availability", "{:?}", waiting.error);
    assert_eq!(waiting.tasks[0].status, "waiting_availability");
    let old_session = waiting.tasks[0].session_id.clone();

    call(&[
        "schedule",
        path(&run),
        "one.txt",
        "2099-02-03T04:05:06+09:00",
    ]);
    let scheduled = workflow::load(&run).unwrap();
    assert_eq!(
        scheduled.tasks[0].restriction.as_ref().unwrap().source,
        "manual_schedule"
    );
    assert_eq!(
        scheduled.tasks[0]
            .restriction
            .as_ref()
            .unwrap()
            .available_at,
        Some(agentconductor::availability::parse_time("2099-02-03T04:05:06+09:00").unwrap())
    );
    let denied = bin()
        .args([
            "reassign",
            path(&run),
            "one.txt",
            "alternate",
            "unregistered",
        ])
        .output()
        .unwrap();
    assert!(!denied.status.success());
    assert_eq!(
        workflow::revision(&workflow::load(&run).unwrap()).unwrap(),
        workflow::revision(&scheduled).unwrap()
    );

    call(&[
        "reassign",
        path(&run),
        "one.txt",
        "alternate",
        "local-model",
    ]);
    let reassigned = workflow::load(&run).unwrap();
    assert!(reassigned.tasks[0].session_id.is_none());
    assert_eq!(
        reassigned.plan.tasks[0].model.as_deref(),
        Some("local-model")
    );
    let outcome = json_call(&["resume-due", path(&run)]);
    assert_eq!(outcome["state"], "waiting_approval");
    let resumed = workflow::load(&run).unwrap();
    assert_eq!(resumed.tasks[0].attempt, 2);
    assert!(old_session.is_some());
    assert!(resumed.tasks[0].session_id.is_some());
    assert_ne!(resumed.tasks[0].session_id, old_session);
    assert_eq!(resumed.tasks[1].attempt, 1);
    assert_eq!(resumed.tasks[2].attempt, 1);
    let store = Store::open(run.join("state.sqlite")).unwrap();
    assert_eq!(store.audit("schedule", 10).unwrap().len(), 1);
    assert!(
        !run.join("availability-coordinator/process/owner.json")
            .exists()
    );
    drop(store);
    fs::remove_dir_all(root).unwrap();
}
