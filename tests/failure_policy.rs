use agentconductor::{
    failure_policy::{Action, Kind, Observation, Stage, policy_for},
    plan::AgentProfile,
};
use serde_json::json;

fn profile(provider: &str) -> AgentProfile {
    serde_json::from_value(json!({"id":provider,"parser":provider,"executable":provider,"args":[]}))
        .unwrap()
}

#[test]
fn captured_codex_unauthorized_blocks_with_a_sign_in_remedy() {
    let profile = profile("codex");
    let evidence = "failed to fetch codex rate limits: 401 Unauthorized";
    let decision = policy_for(&profile).decide(&Observation::text(Stage::Agent, evidence, 100));
    assert_eq!(decision.kind, Kind::SignedOut);
    assert_eq!(decision.action, Action::Block);
    assert_eq!(decision.message, "failure.codex.signed_out");
}

#[test]
fn structured_quota_wins_over_overload_wording() {
    let payload = json!({"api_error":"usage_limit_reached","api_error_status":429,"resets_at":200});
    let profile = profile("claude");
    let mut obs = Observation::text(Stage::Agent, "model is overloaded", 100);
    obs.payload = &payload;
    let decision = policy_for(&profile).decide(&obs);
    assert_eq!(decision.kind, Kind::AccountQuota);
    assert_eq!(decision.action, Action::WaitUntil(200));
    assert_eq!(decision.restriction.unwrap().available_at, Some(200));
}

#[test]
fn every_implementation_uses_the_shared_decisions() {
    let payloads = [
        (
            json!({"type":"provider.transport"}),
            "",
            Kind::Unreachable,
            Action::WaitUntil(160),
        ),
        (
            json!({"status":429,"retry_after":20}),
            "",
            Kind::RateLimit,
            Action::WaitUntil(120),
        ),
        (
            json!({"status":503}),
            "",
            Kind::Unavailable,
            Action::Fallback,
        ),
        (
            json!(null),
            "workspace spend cap",
            Kind::SpendCap,
            Action::Fallback,
        ),
        (
            json!(null),
            "model is overloaded",
            Kind::TransientCapacity,
            Action::WaitUntil(160),
        ),
        (
            json!(null),
            "configuration is invalid",
            Kind::TaskFailure,
            Action::Fail,
        ),
    ];
    for provider in ["claude", "codex", "opencode", "custom"] {
        let profile = profile(provider);
        let policy = policy_for(&profile);
        for (payload, text, kind, action) in &payloads {
            let mut obs = Observation::text(Stage::Agent, text, 100);
            obs.payload = payload;
            let d = policy.decide(&obs);
            assert_eq!(
                (d.kind, d.action),
                (*kind, *action),
                "{provider}: {obs_text}",
                obs_text = obs.text
            );
        }
        let mut obs = Observation::text(Stage::Coordinator, "not JSON", 100);
        obs.exit_code = Some(0);
        obs.invalid_reply = true;
        assert_eq!(policy.decide(&obs).action, Action::Retry, "{provider}");
        obs.attempts.format_retried = true;
        assert_eq!(policy.decide(&obs).action, Action::Fail, "{provider}");
        obs.invalid_reply = false;
        obs.timed_out = true;
        obs.attempts.format_retried = false;
        obs.attempts.goal_rewrite = true;
        assert_eq!(policy.decide(&obs).action, Action::Retry, "{provider}");
        obs.attempts.timeout_retried = true;
        assert_eq!(policy.decide(&obs).action, Action::Fail, "{provider}");
        obs.stopped = true;
        assert_eq!(policy.decide(&obs).kind, Kind::Cancelled, "{provider}");
    }
}

#[test]
fn provider_failures_keep_their_own_messages_and_evidence() {
    for (name, stage, payload, text, kind, action) in [
        (
            "claude",
            Stage::AuthProbe,
            json!({"loggedIn":false}),
            "",
            Kind::SignedOut,
            Action::Block,
        ),
        (
            "claude",
            Stage::Terminal,
            json!(null),
            "Choose the text style",
            Kind::FirstRunSetup,
            Action::Block,
        ),
        (
            "claude",
            Stage::Terminal,
            json!(null),
            "Yes, I trust this folder",
            Kind::TrustPrompt,
            Action::Retry,
        ),
        (
            "codex",
            Stage::Agent,
            json!(null),
            "Not logged in",
            Kind::SignedOut,
            Action::Block,
        ),
        (
            "codex",
            Stage::Agent,
            json!(null),
            "Your access token could not be refreshed because your refresh token has expired.",
            Kind::SignedOut,
            Action::Block,
        ),
        (
            "codex",
            Stage::AuthProbe,
            json!(null),
            "chatgpt authentication required to read rate limits",
            Kind::AccountMode,
            Action::Block,
        ),
        (
            "codex",
            Stage::Agent,
            json!({"error":{"codex_error_info":"usage_limit_exceeded","resets_at":200}}),
            "",
            Kind::AccountQuota,
            Action::WaitUntil(200),
        ),
        (
            "codex",
            Stage::Agent,
            json!(null),
            "You’ve hit your usage limit. Try again at 9:59 AM.",
            Kind::AccountQuota,
            Action::Fallback,
        ),
        (
            "opencode",
            Stage::Agent,
            json!({"error":{"data":{"statusCode":401}}}),
            "model is overloaded",
            Kind::SignedOut,
            Action::Block,
        ),
    ] {
        let profile = profile(name);
        let mut obs = Observation::text(stage, text, 100);
        obs.payload = &payload;
        let d = policy_for(&profile).decide(&obs);
        assert_eq!((d.kind, d.action), (kind, action), "{name}: {text}");
    }
}

#[test]
fn custom_rules_use_the_profile_schema_and_only_match_the_configured_scope() {
    let mut profile = profile("custom");
    profile.agent_settings = Some(json!({
        "schema":"acio.agent/1","capabilities":{"read_only":false,"streaming":true},
        "invocation":{"input":"stdin","args":[]},
        "x-failures":[{"kind":"signed_out","any":["reauthenticate corporate cli"],"stage":"agent"}]
    }));
    let settings = agentconductor::agent_settings::settings_for(
        profile.parser,
        profile.agent_settings.as_ref(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(settings.failures.len(), 1);
    let policy = policy_for(&profile);
    let text = "Reauthenticate corporate CLI";
    assert_eq!(
        policy
            .decide(&Observation::text(Stage::Agent, text, 100))
            .action,
        Action::Block
    );
    assert_eq!(
        policy
            .decide(&Observation::text(Stage::Coordinator, text, 100))
            .action,
        Action::Fail
    );
    profile.agent_settings.as_mut().unwrap()["x-failures"] =
        json!([{"kind":"unsupported_type","status":[401]}]);
    assert!(
        agentconductor::agent_settings::settings_for(
            profile.parser,
            profile.agent_settings.as_ref()
        )
        .is_err()
    );
}

#[test]
fn retained_quota_stage_and_lease_contention_use_distinct_actions() {
    let profile = profile("claude");
    let policy = policy_for(&profile);
    let mut obs = Observation::text(Stage::Quota, "", 100);
    let quota = json!({"status":"available","observed_at":100,"windows":[
        {"label":"five_hour","remaining_percent":0,"resets_at":200},
        {"label":"seven_day_opus","remaining_percent":0,"resets_at":500}
    ]});
    obs.payload = &quota;
    assert_eq!(policy.decide(&obs).action, Action::WaitUntil(200));
    let lease = Observation::text(Stage::Lease, agentconductor::leases::CONTENTION, 100);
    assert_eq!(policy.decide(&lease).kind, Kind::LeaseContention);
    assert_eq!(policy.decide(&lease).action, Action::Block);
}

#[test]
fn claude_trust_retry_stops_after_two_answers() {
    let profile = profile("claude");
    let policy = policy_for(&profile);
    let mut observation = Observation::text(Stage::Terminal, "Enter y/n:", 100);
    for answers in 0..2 {
        observation.attempts.trust_answers = answers;
        assert_eq!(policy.decide(&observation).action, Action::Retry);
    }
    observation.attempts.trust_answers = 2;
    assert_eq!(policy.decide(&observation).action, Action::Block);
}

#[test]
fn claude_auth_probe_requires_explicit_logged_out_at_structured_boundary() {
    let profile = profile("claude");
    let policy = policy_for(&profile);
    let payload = json!({"loggedIn":true,"summary":"Not logged in"});
    let mut obs = Observation::text(Stage::AuthProbe, "Please run /login", 100);
    obs.payload = &payload;
    assert_eq!(policy.decide(&obs).kind, Kind::TaskFailure);
}

#[test]
fn codex_quota_probe_requires_authentication_evidence_not_generic_token_wording() {
    let policy = policy_for(&profile("codex"));
    for detail in [
        "Token count response was malformed",
        "Unexpected counter value 401 in token metadata",
    ] {
        let decision = policy.decide(&Observation::text(Stage::AuthProbe, detail, 100));
        assert_eq!(
            (decision.kind, decision.action),
            (Kind::TaskFailure, Action::Fail),
            "{detail}"
        );
        assert_eq!(
            agentconductor::quota::codex_rate_limit_error(detail),
            agentconductor::ui::messages::text("failure.codex.quota_query"),
            "{detail}"
        );
    }
    for detail in [
        "Access token expired",
        "Refresh token was revoked",
        "HTTP 401: request rejected",
        "401 Unauthorized",
    ] {
        let decision = policy.decide(&Observation::text(Stage::AuthProbe, detail, 100));
        assert_eq!(
            (decision.kind, decision.action),
            (Kind::SignedOut, Action::Block),
            "{detail}"
        );
        assert_eq!(decision.message, "failure.codex.signed_out");
        assert!(decision.restriction.is_none());
    }
    let payload = json!({"error":{"status":401, "message":"request rejected"}});
    let mut obs = Observation::text(Stage::AuthProbe, "", 100);
    obs.payload = &payload;
    assert_eq!(policy.decide(&obs).kind, Kind::SignedOut);
}

#[test]
fn quota_wording_wins_over_capacity_wording_and_never_retries() {
    // GitHub #1218: quota goes to the fallback (or waits for its reset) on every stage, without capacity retries.
    let text = "You've hit your usage limit; the model is at capacity, try a different model";
    for provider in ["claude", "codex", "opencode"] {
        for stage in [Stage::Coordinator, Stage::Agent] {
            let decision =
                policy_for(&profile(provider)).decide(&Observation::text(stage, text, 100));
            assert_eq!(decision.kind, Kind::AccountQuota, "{provider} {stage:?}");
            assert_eq!(decision.action, Action::Fallback, "{provider} {stage:?}");
        }
    }
    let capacity = Observation::text(Stage::Coordinator, "Selected model is at capacity", 100);
    let mut retry = capacity;
    retry.attempts.enough_time_for_retry = true;
    assert_eq!(
        policy_for(&profile("claude")).decide(&retry).action,
        Action::Retry
    );
}
