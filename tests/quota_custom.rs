use agentconductor::{plan::AgentProfile, quota};
use serde_json::json;

#[test]
fn custom_quota_output_maps_a_configured_json_pointer_to_snapshot() {
    let raw = json!({
        "account": {
            "source":"custom-cli quota --json",
            "observed_at":1_800_000_000_i64,
            "windows":[{"bucket":"team","label":"weekly","used_percent":27.0,"remaining_percent":73.0,"window_minutes":10080,"resets_at":1_800_100_000_i64}],
            "budgets":[],"plan_type":"enterprise"
        }
    });
    let snapshot = quota::parse_custom_output(&raw, Some("/account")).unwrap();
    assert_eq!(snapshot.plan_type.as_deref(), Some("enterprise"));
    assert_eq!(
        snapshot.view(1_800_000_001).windows[0].remaining_percent,
        Some(73.0)
    );
}

#[test]
fn custom_quota_output_rejects_invalid_percent_and_bad_pointer() {
    let profile: AgentProfile = serde_json::from_value(json!({
        "id":"internal","parser":"custom","executable":"custom-cli","args":[],
        "quota_command":{"args":["quota","--json"],"output_pointer":"/quota"}
    }))
    .unwrap();
    let mut raw = json!({"quota":{"source":"custom-cli","observed_at":1_800_000_000_i64,"windows":[{"bucket":"team","label":"week","used_percent":140.0}],"budgets":[]}});
    assert!(profile.quota_command.is_some());
    assert!(quota::parse_custom_output(&raw, Some("not/a/pointer")).is_err());
    assert!(quota::parse_custom_output(&raw, Some("/quota")).is_err());
    raw["quota"]["windows"][0]["used_percent"] = json!(20.0);
    assert!(quota::parse_custom_output(&raw, Some("/quota")).is_ok());
}

#[cfg(unix)]
#[tokio::test]
async fn custom_quota_command_runs_argv_and_retains_process_logs() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let raw = json!({"quota":{"source":"fixture","observed_at":now,"windows":[],"budgets":[]}});
    let profile: AgentProfile = serde_json::from_value(json!({
        "id":"internal","parser":"custom","executable":"/bin/echo","args":[],
        "quota_command":{"args":[raw.to_string()],"output_pointer":"/quota"}
    }))
    .unwrap();
    let dir = std::env::temp_dir().join(format!("ac-custom-quota-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let snapshot = quota::query_custom(&profile, &dir).await.unwrap();
    assert_eq!(snapshot.source, "fixture");
    assert!(dir.join("process/stdout.jsonl").is_file());
    assert!(dir.join("process/stderr.log").is_file());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_custom_budget_requires_valid_scope_percentage_and_reset() {
    let mut raw = json!({
        "source":"fixture","observed_at":1_800_000_000_i64,"windows":[],
        "budgets":[{"bucket":"enterprise","scope":"account","unlimited":false,"remaining_percent":42.5,"resets_at":1_800_100_000_i64}]
    });
    let snapshot = quota::parse_custom_output(&raw, Some("")).unwrap();
    assert_eq!(snapshot.budgets[0].remaining_percent, Some(42.5));
    assert!(quota::parse_custom_output(&raw, Some("/missing")).is_err());
    for (field, value) in [
        ("bucket", json!("")),
        ("scope", json!("")),
        ("remaining_percent", json!(-1)),
        ("resets_at", json!(0)),
    ] {
        let original = std::mem::replace(&mut raw["budgets"][0][field], value);
        assert!(quota::parse_custom_output(&raw, None).is_err(), "{field}");
        raw["budgets"][0][field] = original;
    }
    raw["budgets"] = json!(vec![raw["budgets"][0].clone(); 65]);
    assert!(quota::parse_custom_output(&raw, None).is_err());
}

#[cfg(unix)]
#[tokio::test]
async fn custom_quota_command_failures_preserve_logs_without_inventing_quota() {
    use std::fs;

    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    for (name, executable, args, error) in [
        ("timed", "/bin/sleep", vec!["20"], "timed out"),
        ("exit", "/usr/bin/false", vec![], "exited with 1"),
        (
            "non-json",
            "/bin/echo",
            vec!["not quota"],
            "did not return one JSON object",
        ),
        (
            "large",
            "/usr/bin/awk",
            vec!["BEGIN {for (i=0; i<1048577; i++) printf \"x\"}"],
            "exceeds 1 MiB",
        ),
    ] {
        let profile: AgentProfile = serde_json::from_value(json!({
            "id":"internal","parser":"custom","executable":executable,"args":[],
            "quota_command":{"args":args,"timeout_seconds":1}
        }))
        .unwrap();
        let dir = root.join(name);
        let result = quota::query_custom(&profile, &dir).await.unwrap_err();
        assert!(result.contains(error), "{name}: {result}");
        assert!(dir.join("process/stdout.jsonl").is_file());
        assert!(dir.join("process/stderr.log").is_file());
    }
    fs::remove_dir_all(root).unwrap();
}
