//! GitHub #1228: two workspaces on the same login share one quota snapshot.
use agentconductor::{plan::AgentProfile, quota, state::Store};
use serde_json::json;

fn profile(id: &str, environment: serde_json::Value) -> AgentProfile {
    serde_json::from_value(json!({"id":id,"parser":"claude","executable":"must-not-launch","args":[],"environment":environment})).unwrap()
}

#[test]
fn a_snapshot_from_one_workspace_answers_for_the_same_login_elsewhere() {
    let home = std::env::temp_dir().join(format!(
        "ac-quota-account-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    let data = home.join(".agentconductor/workspaces");
    let (a, b, outside) = (data.join("a"), data.join("b"), home.join("outside"));
    for dir in [&a, &b, &outside] {
        std::fs::create_dir_all(dir).unwrap();
    }
    // SAFETY: this test binary has a single test, so no other thread reads HOME.
    unsafe { std::env::set_var("HOME", &home) };
    let now = 1000;
    let event = json!({"type":"rate_limit_event","rate_limit_info":{"status":"allowed","rateLimitType":"five_hour","utilization":0.4,"resetsAt":now + 3600}});
    let snapshot = quota::parse_claude_event(&event, now).unwrap();
    let mut store = Store::open(a.join("quota.sqlite")).unwrap();
    quota::persist(&mut store, &profile("claude", json!({})), Ok(snapshot)).unwrap();

    let missing = json!({"status":"unavailable","windows":[],"refresh_minutes":5});
    let shared = quota::with_account(
        missing.clone(),
        &profile("other-id", json!({})),
        now + 1,
        &b,
    );
    assert_eq!(shared["observed_at"], now);
    assert_eq!(shared["status"], "available");
    assert_eq!(
        shared["refresh_minutes"], 5,
        "local refresh preference remains local"
    );
    let equal_age = json!({"status":"custom","observed_at":now,"windows":[]});
    assert_eq!(
        quota::with_account(
            equal_age.clone(),
            &profile("claude", json!({})),
            now + 1,
            &b
        ),
        equal_age,
        "a shared snapshot must not overwrite equally recent workspace data"
    );
    let different_cli = {
        let mut agent = profile("claude", json!({}));
        agent.executable = "another-account-cli".into();
        agent
    };
    assert_eq!(
        quota::with_account(missing.clone(), &different_cli, now + 1, &b),
        missing,
        "another executable must not reuse the account snapshot"
    );
    assert_eq!(shared["windows"][0]["remaining_percent"], 60.0);

    let other_login = profile("claude", json!({"CLAUDE_CONFIG_DIR":"/elsewhere"}));
    assert_eq!(
        quota::with_account(missing.clone(), &other_login, now + 1, &b),
        missing
    );
    assert_eq!(
        quota::with_account(
            missing.clone(),
            &profile("claude", json!({})),
            now + 1,
            &outside
        ),
        missing
    );
    let newer = json!({"status":"available","observed_at":now + 5,"windows":[]});
    assert_eq!(
        quota::with_account(newer.clone(), &profile("claude", json!({})), now + 6, &b),
        newer
    );
    // Windows keeps the shared SQLite file locked while its connection is cached.
    let _ = std::fs::remove_dir_all(home);
}
