#![cfg(unix)]
use agentconductor::{
    coordinator::fallback::{Chain, Purpose},
    plan::AgentProfile,
    quota,
    state::Store,
};
use serde_json::json;
#[path = "support/workflow.rs"]
mod support;

fn profile(base: &AgentProfile, id: &str) -> AgentProfile {
    let mut agent = base.clone();
    agent.id = id.into();
    agent.quota_group = Some(id.into());
    agent.permission_mode = "read_only".into();
    agent
}

fn restrict(root: &std::path::Path, agent: &AgentProfile) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let snapshot = serde_json::from_value(json!({
        "source":"fixture","observed_at":now,"windows":[],
        "restriction":{"available_at":now+600,"observed_at":now,"reason":"quota","source":"structured_reset"}
    })).unwrap();
    quota::persist(
        &mut Store::open(root.join("quota.sqlite")).unwrap(),
        agent,
        Ok(snapshot),
    )
    .unwrap();
}

#[test]
fn unavailable_intermediate_fallback_uses_the_next_independent_account() {
    let (root, plan) = support::setup("shared");
    let mut first = profile(&plan.agents[0], "first");
    let mut second = profile(&plan.agents[0], "second");
    let third = profile(&plan.agents[0], "third");
    first.fallback = Some(serde_json::from_value(json!({"agent":"second"})).unwrap());
    second.fallback = Some(serde_json::from_value(json!({"agent":"third"})).unwrap());
    restrict(&root, &first);
    restrict(&root, &second);
    let chain = Chain::workspace(
        &root,
        &[first.clone(), second, third],
        &first,
        Purpose::Chat,
    )
    .unwrap();
    let selected = chain.select().unwrap();
    assert_eq!(selected.profile.id, "third");
    let switch = selected.switch.unwrap();
    assert_eq!(switch.from, "first");
    assert_eq!(switch.to, "third");
    assert!(switch.available_at.is_some());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn unknown_fallback_does_not_select_an_unregistered_profile() {
    let (root, plan) = support::setup("shared");
    let mut first = profile(&plan.agents[0], "first");
    first.fallback = Some(serde_json::from_value(json!({"agent":"missing"})).unwrap());
    restrict(&root, &first);
    for purpose in [Purpose::Planning, Purpose::Chat, Purpose::Review] {
        let chain = Chain::workspace(&root, &[first.clone()], &first, purpose).unwrap();
        assert!(chain.select().err().unwrap().contains("restricted"));
    }
    std::fs::remove_dir_all(root).unwrap();
}
