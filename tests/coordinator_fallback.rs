#![cfg(unix)]
use agentconductor::{plan::AgentProfile, quota, state::Store};
use std::{fs, path::Path};

#[path = "support/workflow.rs"]
mod support;

fn profile(profiles: &[AgentProfile], id: &str) -> AgentProfile {
    let mut p = profiles[0].clone();
    p.id = id.into();
    p.quota_group = Some(id.into());
    p.args = vec!["plan".into()];
    p.permission_mode = "read_only".into();
    p.fallback = None;
    p
}

fn set_fallback(profile: &mut AgentProfile, target: &str) {
    profile.fallback = Some(serde_json::from_value(serde_json::json!({"agent":target})).unwrap());
}

fn limit(root: &Path, profile: &AgentProfile, expired: bool) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let snapshot = serde_json::from_value(serde_json::json!({
        "source":"fixture","observed_at":now,"windows":[],
        "restriction":{"available_at":if expired { now-1 } else { now+900 },
            "observed_at":now,"reason":"usage limit","source":"structured_reset"}
    }))
    .unwrap();
    quota::persist(
        &mut Store::open(root.join("quota.sqlite")).unwrap(),
        profile,
        Ok(snapshot),
    )
    .unwrap();
}

#[tokio::test]
async fn planning_dispatches_the_safe_fallback_and_switches_back_after_reset() {
    let (root, plan) = support::setup("shared");
    let mut primary = profile(&plan.agents, "primary");
    // The selected primary writes this diagnostic when called with unexpected arguments.
    primary.executable = "/usr/bin/false".into();
    set_fallback(&mut primary, "mock");
    let fallback = profile(&plan.agents, "mock");
    let profiles = vec![primary.clone(), fallback];
    limit(&root, &primary, false);
    let result = agentconductor::planner::generate(
        "Create three files",
        &profiles,
        "primary",
        &root.join("repo"),
        &root.join("planning"),
    )
    .await
    .unwrap();
    assert_eq!(result.tasks.len(), 3);
    assert_eq!(result.agents[0].id, "primary");
    limit(&root, &primary, true);
    assert!(
        agentconductor::planner::generate(
            "Create three files",
            &profiles,
            "primary",
            &root.join("repo"),
            &root.join("planning-again")
        )
        .await
        .is_err(),
        "expired restriction should route back to primary"
    );
    fs::remove_dir_all(root).unwrap();
}

fn script(root: &Path, name: &str, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let file = root.join(name);
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o700)).unwrap();
    file.to_string_lossy().into_owned()
}

#[tokio::test]
async fn planning_retries_only_a_provider_restriction_and_retains_attempt_logs() {
    let (root, plan) = support::setup("shared");
    let mut primary = profile(&plan.agents, "primary");
    primary.executable = script(&root, "limited", "echo 'quota exceeded' >&2; exit 1");
    set_fallback(&mut primary, "mock");
    let fallback = profile(&plan.agents, "mock");
    let profiles = [primary, fallback];
    let artifacts = root.join("planning");
    agentconductor::planner::generate(
        "Create three files",
        &profiles,
        "primary",
        &root.join("repo"),
        &artifacts,
    )
    .await
    .unwrap();
    assert!(artifacts.join("process/stderr.log").is_file());
    assert!(artifacts.join("process-fallback-1/stdout.jsonl").is_file());
    let receipt: serde_json::Value =
        serde_json::from_slice(&fs::read(artifacts.join("coordinator-fallback.json")).unwrap())
            .unwrap();
    assert_eq!(receipt["to"], "mock");
    assert_eq!(receipt["reason"], "account_limit");
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn chat_uses_verified_read_only_arguments_and_reports_the_acting_coordinator() {
    use agentconductor::coordinator::fallback::{Chain, Purpose};
    let (root, plan) = support::setup("shared");
    let mut primary = profile(&plan.agents, "primary");
    primary.executable = script(
        &root,
        "limited-chat",
        "echo 'rate limit reached' >&2; exit 1",
    );
    let mut unsafe_target = profile(&plan.agents, "unsafe");
    unsafe_target.permission_mode = "unverified".into();
    let mut fallback = profile(&plan.agents, "fallback");
    fallback.executable = script(
        &root,
        "fallback-chat-cli",
        r#"
        [ "$1" = "--read-only" ] || exit 99
        cat >/dev/null
        echo '{"type":"result","payload":{"answer":"Fallback answer"}}'
    "#,
    );
    fallback.read_only_args = Some(vec!["--read-only".into()]);
    set_fallback(&mut primary, "unsafe");
    set_fallback(&mut unsafe_target, "fallback");
    let profiles = [primary.clone(), unsafe_target, fallback];
    let turns = agentconductor::chat::next_turns(Vec::new(), "What was tested?").unwrap();
    let mut chain = Chain::workspace(&root, &profiles, &primary, Purpose::Chat).unwrap();
    let answer = agentconductor::chat::ask_with_fallback(
        &mut chain,
        &root.join("repo"),
        &root.join("chat"),
        &turns,
        "English",
        "",
    )
    .await
    .unwrap();
    assert_eq!(answer["answer"], "Fallback answer");
    assert_eq!(answer["coordinator"], "fallback");
    assert_eq!(answer["fallback"]["reason"], "rate_limit");
    let following = Chain::workspace(&root, &profiles, &primary, Purpose::Chat).unwrap();
    assert_eq!(following.select().unwrap().profile.id, "fallback");
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn review_uses_an_available_alternate_and_keeps_the_operator_merge_gate() {
    let (root, mut plan) = support::setup("worktree");
    let mut primary = profile(&plan.agents, "reviewer");
    primary.executable = script(&root, "bad-review", "echo 'spend cap reached' >&2; exit 1");
    let mut fallback = profile(&plan.agents, "alternate");
    fallback.args = vec!["review-accept".into()];
    set_fallback(&mut primary, "alternate");
    plan.agents.extend([primary, fallback]);
    let dir = root.join("run");
    let run = agentconductor::workflow::run(plan, &root.join("repo"), &dir, 20)
        .await
        .unwrap();
    assert_eq!(run.state, "waiting_approval");
    let review = agentconductor::workflow::review(&dir, "reviewer", false)
        .await
        .unwrap();
    assert_eq!(review.summary, "Evidence verified");
    let store = Store::open(dir.join("state.sqlite")).unwrap();
    assert_eq!(
        store.document("coordinator_review").unwrap()["coordinator"],
        "alternate"
    );
    let activity = store.history(30).unwrap();
    assert!(
        activity
            .iter()
            .any(|row| row["event"] == "coordinator_fallback"
                && row["payload"]["from"] == "reviewer"
                && row["payload"]["to"] == "alternate")
    );
    assert!(agentconductor::workflow::merge(&dir).is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn inactive_fallback_and_cyclic_restrictions_return_the_existing_wait() {
    use agentconductor::coordinator::fallback::{Chain, Purpose};
    let (root, plan) = support::setup("shared");
    let mut primary = profile(&plan.agents, "primary");
    let mut other = profile(&plan.agents, "other");
    limit(&root, &primary, false);
    let no_fallback = Chain::workspace(&root, &[], &primary, Purpose::Review).unwrap();
    assert_eq!(
        no_fallback.select().err().unwrap(),
        "review coordinator account is restricted; schedule or choose another registered coordinator"
    );
    set_fallback(&mut primary, "other");
    set_fallback(&mut other, "primary");
    limit(&root, &primary, false);
    limit(&root, &other, false);
    let chain = Chain::workspace(
        &root,
        &[primary.clone(), other],
        &primary,
        Purpose::Planning,
    )
    .unwrap();
    assert!(
        chain
            .select()
            .err()
            .unwrap()
            .contains("account is restricted")
    );
    fs::remove_dir_all(root).unwrap();
}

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
