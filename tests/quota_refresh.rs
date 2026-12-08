use agentconductor::quota::{due_by_profile, refresh_due};
use serde_json::json;
use std::collections::BTreeMap;

#[test]
fn per_agent_refresh_policy_matches_the_configured_interval() {
    assert!(refresh_due(None, 0, 5));
    assert!(!refresh_due(Some(0), 299_999, 5));
    assert!(refresh_due(Some(0), 300_000, 5));
    assert!(refresh_due(Some(10), 0, 5));
    assert!(refresh_due(Some(0), 60_000, 1));
    assert!(!refresh_due(Some(0), 300_000, 10));
    assert!(refresh_due(Some(0), 600_000, 10));
    assert!(!refresh_due(Some(0), 60_000, 0));
}

#[test]
fn due_map_uses_each_paid_profile_interval_and_omits_custom_agents() {
    let profiles: Vec<agentconductor::plan::AgentProfile> = serde_json::from_value(json!([
        {"id":"claude","parser":"claude","executable":"claude","args":[],"quota_refresh_minutes":1},
        {"id":"codex","parser":"codex","executable":"codex","args":[],"quota_refresh_minutes":5},
        {"id":"internal","parser":"custom","executable":"custom-cli","args":[],"quota_refresh_minutes":1}
    ]))
    .unwrap();
    let last = BTreeMap::from([("claude".into(), 0), ("codex".into(), 0)]);
    let due = due_by_profile(&profiles, &last, &json!({}), 60_000);
    assert_eq!(due["claude"], true);
    assert_eq!(due["codex"], false);
    assert!(due.get("internal").is_none());
}

#[test]
fn due_map_includes_custom_agents_only_when_their_quota_command_is_configured() {
    let profiles: Vec<agentconductor::plan::AgentProfile> = serde_json::from_value(json!([
        {"id":"internal","parser":"custom","executable":"custom-cli","args":[],"quota_command":{"args":["quota","--json"]}},
        {"id":"other","parser":"custom","executable":"other","args":[]}
    ])).unwrap();
    let due = due_by_profile(&profiles, &BTreeMap::new(), &json!({}), 60_000);
    assert_eq!(due["internal"], true);
    assert!(due.get("other").is_none());
}

#[test]
fn startup_and_room_pass_last_attempts_for_rust_refresh_decisions() {
    let startup = include_str!("../src/ui/startup.js");
    let room = concat!(
        include_str!("../src/ui/room.js"),
        include_str!("../src/ui/room_render.js")
    );
    assert!(!startup.contains("function quotaRefreshDue"));
    assert!(!room.contains("function quotaRefreshDue"));
    assert!(startup.contains("quota_refresh_last:Object.fromEntries(quotaRefreshed)"));
    assert!(room.contains("quota_refresh_last:Object.fromEntries(quotaRefreshed)"));
    assert!(startup.contains("state?.quota_refresh_due?.[p.id]"));
    assert!(room.contains("snapshot.quota_refresh_due?.[a.id]"));
}

#[test]
fn a_fresh_observed_snapshot_counts_as_a_refresh() {
    // GitHub #1228: a stream rate_limit_event (or another workspace's probe) means no quota process starts.
    let profiles: Vec<agentconductor::plan::AgentProfile> = serde_json::from_value(json!([
        {"id":"claude","parser":"claude","executable":"claude","args":[],"quota_refresh_minutes":5}
    ]))
    .unwrap();
    let never = BTreeMap::new();
    let due = |observed: u64, now: u64| {
        due_by_profile(
            &profiles,
            &never,
            &json!({"claude":{"observed_at":observed}}),
            now,
        )["claude"]
            .clone()
    };
    assert_eq!(due(1000, 1_000_000 + 299_999), false);
    assert_eq!(due(1000, 1_000_000 + 300_000), true);
    assert_eq!(
        due_by_profile(
            &profiles,
            &never,
            &json!({"claude":{"status":"unavailable"}}),
            1
        )["claude"],
        true
    );
}
