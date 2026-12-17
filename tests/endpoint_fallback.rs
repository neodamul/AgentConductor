//! #1192: plain-text CLI connection failures use the reviewed fallback.
use agentconductor::{plan::Fallback, workflow};
#[path = "support/workflow.rs"]
mod support;

async fn run_case(stream: &str, with_fallback: bool) {
    let (root, mut plan) = support::setup("worktree");
    plan.tasks.truncate(1);
    let run = root.join("run");
    let mut endpoint = root.join("endpoint-fixture");
    if cfg!(windows) {
        endpoint.set_extension("exe");
    }
    assert!(
        std::process::Command::new("rustc")
            .args(["tests/support/endpoint_fixture.rs", "-o"])
            .arg(&endpoint)
            .status()
            .unwrap()
            .success()
    );
    if with_fallback {
        let mut backup = plan.agents[0].clone();
        backup.id = "backup".into();
        backup.quota_group = Some("backup-account".into());
        plan.agents[0].fallback = Some(Fallback {
            agent: backup.id.clone(),
            model: None,
            effort: None,
        });
        plan.agents.push(backup);
    }
    plan.agents[0].quota_group = Some("unavailable-account".into());
    plan.agents[0].executable = endpoint.to_string_lossy().into_owned();
    plan.agents[0].args = vec![stream.into()];
    plan.tasks[0].test_command = vec![endpoint.to_string_lossy().into_owned(), "verify".into()];
    if stream == "retry" {
        plan.agents[0].agent_settings = Some(serde_json::json!({
            "schema":"acio.agent/1",
            "capabilities":{"read_only":false,"streaming":true},
            "invocation":{"executable":"fixture","input":"stdin","args":[]},
            "x-retry-event": {"event_type":"retrying","error_pointer":"/fault","consecutive":3}
        }));
    }
    // The stop takes up to 2 x 5 s signal grace on Windows (CTRL_BREAK is ignored), so the limit sits
    // above that: a cutoff ends well inside it, a missed cutoff runs past it.
    let limit = 30;
    let report = workflow::run(plan, &root.join("repo"), &run, limit)
        .await
        .unwrap();
    let task = &report.tasks[0];
    if stream == "retry" {
        // GitHub #1349: judge the cut-off attempt itself; the whole run also includes the fallback attempt,
        // its verification and Git work, which a slow machine can stretch past the task limit.
        let process = run.join("task-0").join("process");
        let owner: serde_json::Value =
            serde_json::from_slice(&std::fs::read(process.join("owner.json")).unwrap()).unwrap();
        let time = |name: &str, created: bool| {
            let meta = std::fs::metadata(process.join(name)).unwrap();
            if created {
                meta.created()
            } else {
                meta.modified()
            }
            .unwrap()
        };
        let attempt = time("owner.json", false)
            .duration_since(time("stdout.jsonl", true))
            .unwrap_or_default();
        let evidence = format!(
            "owner {owner}, stop marker {}, attempt {attempt:?}, stdout {:?}",
            process.join("provider-unreachable.stop").exists(),
            std::fs::read_to_string(process.join("stdout.jsonl")).unwrap_or_default()
        );
        assert_eq!(
            owner["stopped"], true,
            "the retry rule must stop the CLI: {evidence}"
        );
        assert_eq!(
            owner["timed_out"], false,
            "the cutoff must precede the task limit: {evidence}"
        );
        assert!(
            attempt < std::time::Duration::from_secs(limit),
            "retry cutoff used the full task limit: {evidence}"
        );
    }
    if with_fallback {
        assert_eq!(report.state, "waiting_approval", "{:?}", task.error);
        assert_eq!(report.plan.tasks[0].agent, "backup");
        assert_eq!(task.attempt, 2);
        assert_eq!(task.status, "completed");
        assert_eq!(
            report.account_restrictions["unavailable-account"].source,
            "unreachable"
        );
        let log = agentconductor::state::Store::open(run.join("state.sqlite"))
            .unwrap()
            .history(200)
            .unwrap();
        assert!(
            log.iter().any(|event| {
                event["event"] == "handoff"
                    && event["payload"]["trigger"] == "quota_fallback"
                    && event["payload"]["restriction"]["source"] == "unreachable"
            }),
            "the fallback history must carry the reason"
        );
    } else {
        assert_eq!(task.status, "failed", "{:?}", task.error);
        assert_eq!(task.attempt, 1);
        assert_eq!(
            task.error.as_deref(),
            Some(agentconductor::ui::messages::text(
                "room.provider_unreachable"
            ))
        );
    }
    workflow::release_run_worktrees(&run);
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn plain_stderr_connection_failure_moves_to_reviewed_fallback() {
    run_case("stderr", true).await;
}

#[tokio::test]
async fn plain_stdout_connection_failure_moves_to_reviewed_fallback() {
    run_case("stdout", true).await;
}

#[tokio::test]
async fn connection_failure_without_fallback_is_terminal_and_actionable() {
    run_case("stderr", false).await;
}

#[tokio::test]
async fn declared_custom_retry_trait_cuts_off_a_live_cli_before_the_task_timeout() {
    run_case("retry", true).await;
}
