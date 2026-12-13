use super::*;
#[tokio::test]
async fn planning_auth_block_keeps_the_provider_and_preserves_the_raw_log() {
    use agentconductor::coordinator::fallback::{Chain, Purpose};
    let (root, plan) = support::setup("shared");
    let mut primary = profile(&plan.agents, "primary");
    configure_codex_auth_failure(&root, &mut primary);
    set_fallback(&mut primary, "mock");
    let profiles = [primary.clone(), profile(&plan.agents, "mock")];
    let artifacts = root.join("planning-auth");
    let error = agentconductor::planner::generate(
        "Create three files",
        &profiles,
        "primary",
        &root.join("repo"),
        &artifacts,
    )
    .await
    .unwrap_err();
    assert!(
        error.contains(agentconductor::ui::messages::text(
            "failure.codex.signed_out"
        )),
        "{error}"
    );
    assert!(
        fs::read_to_string(artifacts.join("process/stdout.jsonl"))
            .unwrap()
            .contains("401 Unauthorized")
    );
    assert!(!artifacts.join("process-fallback-1").exists());
    assert_eq!(
        Chain::workspace(&root, &profiles, &primary, Purpose::Planning)
            .unwrap()
            .select()
            .unwrap()
            .profile
            .id,
        "primary",
    );
    fs::remove_dir_all(root).unwrap();
}

fn configure_codex_auth_failure(root: &Path, agent: &mut AgentProfile) {
    agent.parser = agentconductor::protocol::Provider::Codex;
    agent.args = vec!["exec".into(), "-".into(), "--json".into()];
    agent.executable = script(
        root,
        "signed-out",
        r#"
        printf '%s\n' '{"type":"error","message":"401 Unauthorized"}'
        printf '%s\n' '{"type":"turn.failed","error":{"message":"usage limit reached"}}'
        exit 1
    "#,
    );
}

#[tokio::test]
async fn worker_auth_block_wins_over_later_quota_evidence() {
    let (root, mut plan) = support::setup("shared");
    let mut auth_agent = plan.agents[0].clone();
    auth_agent.id = "signed-out".into();
    configure_codex_auth_failure(&root, &mut auth_agent);
    set_fallback(&mut auth_agent, "mock");
    plan.tasks.truncate(1);
    plan.tasks[0].agent = auth_agent.id.clone();
    plan.agents.push(auth_agent);
    let report = agentconductor::workflow::run(plan, &root.join("repo"), &root.join("run"), 20)
        .await
        .unwrap();
    let task = &report.tasks[0];
    assert_eq!(task.status, "blocked", "{:?}", task.error);
    let error = task.error.as_deref().unwrap();
    assert!(error.contains(agentconductor::ui::messages::text(
        "failure.codex.signed_out"
    )));
    assert!(error.contains("401 Unauthorized"));
    assert_eq!(report.plan.tasks[0].agent, "signed-out");
    assert!(task.restriction.is_none());
    assert!(report.account_restrictions.is_empty());
    fs::remove_dir_all(root).unwrap();
}
