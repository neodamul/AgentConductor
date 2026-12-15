#[path = "support/workflow.rs"]
mod support;

use agentconductor::{git::Repository, state::Store, workflow};
use std::{fs, path::PathBuf};

fn paths(task: &agentconductor::plan::Task) -> Vec<&str> {
    task.paths.iter().map(String::as_str).collect()
}

#[test]
fn parent_scope_replaces_only_its_own_descendants() {
    let (root, mut plan) = support::setup("shared");
    plan.tasks[0].paths = ["src/control/model", "src/control/target", "one.txt"]
        .map(String::from)
        .into();
    let amended = workflow::guardrail::amend(&plan, 0, &["src/control".into()], &[]).unwrap();
    assert_eq!(paths(&amended.plan.tasks[0]), ["one.txt", "src/control"]);
    assert_eq!(amended.plan.tasks[1].paths, plan.tasks[1].paths);
    assert!(amended.risk.is_none());
    plan.tasks[1].paths = vec!["src/control/foreign".into()];
    assert!(workflow::guardrail::amend(&plan, 0, &["src/control".into()], &[]).is_err());
    fs::remove_dir_all(root).unwrap();
}

async fn failed_scope_run(mode: &str) -> (PathBuf, PathBuf, workflow::Report) {
    let (root, mut plan) = support::setup("shared");
    let repo = root.join("repo");
    fs::create_dir_all(repo.join("src/control")).unwrap();
    fs::write(repo.join("src/control/model.txt"), "baseline").unwrap();
    let git = Repository::open(&repo).unwrap();
    git.command(&["add", "."]).unwrap();
    git.command(&["commit", "-m", "Add task source"]).unwrap();
    plan.tasks.truncate(2);
    plan.tasks[0].prompt = "src/control/repair.txt".into();
    plan.tasks[0].paths = vec!["src/control/model.txt".into()];
    for task in &mut plan.tasks {
        task.test_command = vec!["git".into(), "diff".into(), "--check".into()];
    }
    plan.tasks[1].depends_on = vec![plan.tasks[0].id.clone()];
    let mut coordinator = plan.agents[0].clone();
    coordinator.id = "coordinator".into();
    coordinator.permission_mode = "read_only".into();
    coordinator.executable = support::amend_fixture().to_string_lossy().into_owned();
    coordinator.args = vec![mode.into()];
    let run = root.join("run");
    fs::write(
        agentconductor::native_guard::orchestrator_path(&run),
        serde_json::to_vec(&coordinator).unwrap(),
    )
    .unwrap();
    let report = workflow::run(plan, &repo, &run, 10).await.unwrap();
    assert_eq!(report.state, "failed", "{:?}", report.error);
    assert!(workflow::repairable(&report), "{:?}", report.error);
    (root, run, report)
}

#[tokio::test]
async fn a_refusal_is_returned_once_and_a_valid_narrow_retry_finishes() {
    let (root, run, failed) = failed_scope_run("1301-retry").await;
    let repaired = workflow::repair(&run, 10, failed).await.unwrap();
    assert_eq!(
        repaired.state, "waiting_approval",
        "{:?} {:?}",
        repaired.error, repaired.review_error
    );
    assert_eq!(repaired.review_round, 2);
    assert_eq!(paths(&repaired.plan.tasks[0]), ["src/control"]);
    assert_eq!(paths(&repaired.plan.tasks[1]), ["two.txt"]);
    let store = Store::open(run.join("state.sqlite")).unwrap();
    let rows = store.audit("amendment", 10).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["status"], "refused");
    assert_eq!(rows[1]["status"], "applied");
    assert_eq!(
        rows[1]["previous"]["paths"],
        serde_json::json!(["src/control/model.txt"])
    );
    assert_eq!(
        rows[1]["changes"][0]["replaced_paths"],
        serde_json::json!(["src/control/model.txt"])
    );
    assert!(!run.join("review-3").exists());
    drop(store);
    let id = rows[1]["id"].as_str().unwrap();
    workflow::amendment_undo(&run, id).unwrap();
    assert_eq!(
        paths(&workflow::load(&run).unwrap().plan.tasks[0]),
        ["src/control/model.txt"]
    );
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn a_second_refusal_preserves_every_original_task_and_escalates() {
    let (root, run, failed) = failed_scope_run("1301-refuse").await;
    let before = failed.plan.tasks.clone();
    let stopped = workflow::repair(&run, 10, failed).await.unwrap();
    assert_eq!(stopped.state, "blocked");
    assert_eq!(stopped.review_round, 2);
    for (actual, prior) in stopped.plan.tasks.iter().zip(&before) {
        assert_eq!(actual.paths, prior.paths);
    }
    let store = Store::open(run.join("state.sqlite")).unwrap();
    let rows = store.audit("amendment", 10).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["status"], "refused");
    assert_eq!(rows[1]["status"], "escalated");
    assert!(!run.join("review-3").exists());
    drop(store);
    fs::remove_dir_all(root).unwrap();
}
