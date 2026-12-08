use super::*;

fn fixture(
    profile: &str,
    stdout_text: &str,
    stderr_text: &str,
) -> (AgentProfile, crate::process::ProcessResult, PathBuf) {
    let id = crate::native_guard::session_id().unwrap();
    let root = std::env::temp_dir().join(format!("ac-endpoint-retry-{id}"));
    std::fs::create_dir(&root).unwrap();
    let stdout = root.join("stdout.jsonl");
    let stderr = root.join("stderr.log");
    std::fs::write(&stdout, stdout_text).unwrap();
    std::fs::write(&stderr, stderr_text).unwrap();
    let profile = serde_json::from_str(profile).unwrap();
    let result = crate::process::ProcessResult {
        exit_code: Some(1),
        termination_signal: None,
        timed_out: false,
        stopped: false,
        stdout,
        stderr,
    };
    (profile, result, root)
}

#[test]
fn custom_plain_stderr_is_detected() {
    let (profile, result, root) = fixture(
        r#"{"id":"custom","executable":"x","args":[],"parser":"custom"}"#,
        "",
        "connection refused",
    );
    assert_eq!(
        process_failure(&profile, &result, 10, Stage::Agent)
            .unwrap()
            .restriction
            .unwrap()
            .source,
        "unreachable"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn opencode_retry_trait_uses_its_configured_threshold() {
    let event =
        r#"{"type":"retry","error":{"type":"provider.transport","message":"ECONNREFUSED"}}"#;
    let (profile, result, root) = fixture(
        r#"{"id":"opencode","executable":"opencode","args":[],"parser":"opencode"}"#,
        &format!("{event}\n{event}\n"),
        "",
    );
    assert!(process_failure(&profile, &result, 10, Stage::Agent).is_none());
    let (profile, result, second_root) = fixture(
        r#"{"id":"opencode","executable":"opencode","args":[],"parser":"opencode"}"#,
        &format!("{event}\n{event}\n{event}\n"),
        "",
    );
    assert_eq!(
        process_failure(&profile, &result, 10, Stage::Agent)
            .unwrap()
            .restriction
            .unwrap()
            .source,
        "unreachable"
    );
    std::fs::remove_dir_all(root).unwrap();
    std::fs::remove_dir_all(second_root).unwrap();
}

#[test]
fn successful_plain_output_does_not_change_routing() {
    let (profile, mut result, root) = fixture(
        r#"{"id":"custom","executable":"x","args":[],"parser":"custom"}"#,
        "A test doc example said connection refused",
        "",
    );
    result.exit_code = Some(0);
    assert!(process_failure(&profile, &result, 10, Stage::Agent).is_none());
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn operator_stop_takes_priority_over_retry_events() {
    let event = r#"{"type":"retry","error":{"type":"provider.transport"}}"#;
    let (profile, _, root) = fixture(
        r#"{"id":"opencode","executable":"x","args":[],"parser":"opencode"}"#,
        "",
        "",
    );
    let user_stop = root.join("stop.request");
    let (_, restriction) = tokio::time::timeout(
        Duration::from_secs(5),
        watch_endpoint_retries(&profile, &root, Some(&user_stop), 10, |marker| {
            let root = root.clone();
            let user_stop = user_stop.clone();
            async move {
                let marker = marker.unwrap();
                tokio::fs::write(&user_stop, "requested").await.unwrap();
                tokio::fs::write(
                    root.join("stdout.jsonl"),
                    format!("{event}\n{event}\n{event}\n"),
                )
                .await
                .unwrap();
                while tokio::fs::read_to_string(&marker).await.as_deref().ok()
                    != Some("operator stop")
                {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                Ok(())
            }
        }),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(restriction.is_none());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn codex_auth_failure_outweighs_later_quota_noise() {
    let (profile, result, root) = fixture(
        r#"{"id":"codex","executable":"codex","args":[],"parser":"codex"}"#,
        r#"{"type":"error","message":"401 Unauthorized"}
{"type":"turn.failed","error":{"message":"rate limit","resets_at":100}}
"#,
        "",
    );
    let decision = process_failure(&profile, &result, 10, Stage::Coordinator).unwrap();
    assert_eq!(decision.action, Action::Block);
    assert_eq!(decision.message, "failure.codex.signed_out");
    assert!(decision.restriction.is_none());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn opencode_quota_retry_event_stops_at_the_first_one() {
    // GitHub #1218: an exhausted account is not retried by the CLI three times before the fallback.
    let event = r#"{"type":"retry","error":{"message":"You've hit your usage limit. Try again at 2026-12-08T14:18:00+09:00."}}"#;
    let (profile, result, root) = fixture(
        r#"{"id":"opencode","executable":"opencode","args":[],"parser":"opencode"}"#,
        &format!("{event}\n"),
        "",
    );
    let decision = process_failure(&profile, &result, 10, Stage::Agent).unwrap();
    assert_eq!(decision.kind, Kind::AccountQuota);
    assert_ne!(decision.action, Action::Retry);
    std::fs::remove_dir_all(root).unwrap();
}
