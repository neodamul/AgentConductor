use agentconductor::{
    availability::{Restriction, parse_time},
    failure_policy::{Observation, Stage, UNREACHABLE_RETRY_SECONDS, policy_for},
    plan::AgentProfile,
};
use serde_json::{Value, json};

fn detect(payload: &Value, text: &str, now: i64) -> Option<Restriction> {
    let profile: AgentProfile =
        serde_json::from_value(json!({"id":"custom","executable":"x","args":[]})).unwrap();
    let mut obs = Observation::text(Stage::Agent, text, now);
    obs.payload = payload;
    policy_for(&profile).decide(&obs).restriction
}

#[test]
fn quota_reset_is_exact_and_ambiguous_prose_needs_manual_schedule() {
    let restriction = detect(
        &json!({"error":{"code":"rate_limit_exceeded","resets_at":2000000000}}),
        "",
        100,
    )
    .unwrap();
    assert_eq!(restriction.available_at, Some(2000000000));
    assert_eq!(
        detect(
            &json!({}),
            "You've hit your usage limit; resets tomorrow at 2pm",
            100
        )
        .unwrap()
        .available_at,
        None
    );
    assert!(
        detect(
            &json!({"error":{"code":"authentication_failed"}}),
            "login required",
            100
        )
        .is_none()
    );
}

#[test]
fn timestamp_offsets_and_relative_retry_are_unambiguous() {
    assert_eq!(
        parse_time("2026-10-10T09:00:00+09:00").unwrap(),
        parse_time("2026-10-10T00:00:00Z").unwrap()
    );
    assert!(parse_time("2026-10-10 09:00").is_err());
    assert_eq!(
        detect(
            &json!({"error":{"code":"overloaded","retry_after":30}}),
            "",
            100
        )
        .unwrap()
        .available_at,
        Some(130)
    );
    assert_eq!(
        detect(
            &json!({}),
            "Rate limit exceeded. Retry at 2026-10-10T09:00:00+09:00",
            100
        )
        .unwrap()
        .available_at,
        Some(parse_time("2026-10-10T00:00:00Z").unwrap())
    );
}

#[test]
fn multiple_windows_wait_for_last_exhausted_reset_and_do_not_guess() {
    let limit = json!({"error":{"code":"usage_limit_reached"}, "rateLimits":{"primary":{"usedPercent":100,"resetsAt":200},"secondary":{"usedPercent":100,"resetsAt":400}}});
    assert_eq!(detect(&limit, "", 100).unwrap().available_at, Some(400));
    assert!(detect(&json!({"resetsAt":300}), "normal progress", 100).is_none());
    assert_eq!(
        detect(
            &json!({"error":{"code":"rate_limit_exceeded","retry_after":-2}}),
            "",
            100
        )
        .unwrap()
        .available_at,
        None
    );
}

#[test]
fn timestamp_in_nested_error_and_structured_http_status_are_detected() {
    let message = json!({"error":{"message":"Usage limit reached. Retry at 2026-10-10T00:00:00Z"}});
    assert_eq!(
        detect(&message, &message.to_string(), 100)
            .unwrap()
            .available_at,
        Some(parse_time("2026-10-10T00:00:00Z").unwrap())
    );
    assert!(detect(&json!({"error":{"status":429,"retry_after":60}}), "", 100).is_some());
    assert!(detect(&json!({"error":{"status":401}}), "", 100).is_none());
}

#[test]
fn observed_codex_weekly_limit_is_a_restriction_that_needs_a_manual_schedule() {
    // Verbatim shape observed from codex-cli 0.162.1 on 2026-10-11: a local wall-clock
    // date without a UTC offset is ambiguous, so no reset time is invented.
    let message = "You’ve hit your usage limit. Upgrade to Pro (https://chatgpt.com/explore/pro), visit https://chatgpt.com/settings/usage to purchase more credits or try again at Oct 16th, 2026 9:59 AM.";
    let payload = json!({"type":"turn.failed","error":{"message":message}});
    let restriction = detect(&payload, message, 100).expect("usage limit is a restriction");
    assert_eq!(restriction.available_at, None);
    assert_eq!(restriction.observed_at, 100);
}

#[test]
fn workspace_spend_cap_is_a_limit_not_a_plain_failure() {
    let payload = json!({"error":{"message":"You hit your spend cap set by the owner of your workspace. Ask an owner to increase your spend cap to continue."},"type":"turn.failed"});
    let restriction =
        detect(&payload, &payload.to_string(), 100).expect("spend cap restricts the account");
    assert_eq!(restriction.available_at, None);
    // The exact line the CLI printed, with no spaces, read from stderr or as plain text.
    let raw = r#"{"error":{"message":"You hit your spend cap set by the owner of your workspace. Ask an owner to increase your spend cap to continue."},"type":"turn.failed"}"#;
    assert_eq!(payload.to_string(), raw);
    assert!(detect(&serde_json::Value::Null, raw, 100).is_some());
}

#[test]
fn unreachable_endpoints_are_provider_agnostic_restrictions() {
    assert_eq!(
        detect(&json!({"error":{"type":"provider.transport"}}), "", 100)
            .unwrap()
            .source,
        "unreachable"
    );
    for payload in [
        json!({"type":"error","error":{"type":"provider.transport","message":"ECONNREFUSED 127.0.0.1:1234"}}),
        json!({"type":"error","api_error":"ENOTFOUND"}),
        json!({"type":"turn.failed","error":{"message":"EHOSTUNREACH"}}),
        json!({"type":"error","message":"connect ETIMEDOUT"}),
    ] {
        let restriction = detect(&payload, &payload.to_string(), 100).unwrap();
        assert_eq!(restriction.source, "unreachable");
        assert_eq!(
            restriction.available_at,
            Some(100 + UNREACHABLE_RETRY_SECONDS)
        );
    }
    for text in [
        "connection refused",
        "could not resolve host",
        "network is unreachable",
    ] {
        assert_eq!(
            detect(&json!(null), text, 100).unwrap().source,
            "unreachable"
        );
    }
    assert!(
        detect(
            &json!(null),
            "request timed out while reading response",
            100
        )
        .is_none()
    );
    assert!(detect(&json!(null), "ETIMEDOUT while reading response", 100).is_none());
}
