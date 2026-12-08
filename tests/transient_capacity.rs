//! User decision 2026-10-14: "Selected model is at capacity. Please try a different model" is
//! momentary; a run retries the task after a short wait, at most three times.
use agentconductor::{
    failure_policy::{Action, Attempts, Observation, Stage, TRANSIENT_RETRY_SECONDS, policy_for},
    plan::AgentProfile,
};
use serde_json::json;

#[test]
fn a_model_at_capacity_is_a_short_transient_restriction() {
    let message = "Selected model is at capacity. Please try a different model";
    let profile: AgentProfile =
        serde_json::from_value(json!({"id":"custom","executable":"x","args":[]})).unwrap();
    let policy = policy_for(&profile);
    let restriction = policy
        .decide(&Observation::text(Stage::Agent, message, 1_000))
        .restriction
        .unwrap();
    assert_eq!(restriction.source, "transient_capacity");
    assert_eq!(
        restriction.available_at,
        Some(1_000 + TRANSIENT_RETRY_SECONDS)
    );
    // Ordinary failures stay failures.
    assert!(
        policy
            .decide(&Observation::text(Stage::Agent, "syntax error", 1_000))
            .restriction
            .is_none()
    );
}

#[test]
fn the_coordinator_asks_again_after_a_capacity_reply() {
    let profile: AgentProfile =
        serde_json::from_value(json!({"id":"custom","executable":"x","args":[]})).unwrap();
    let policy = policy_for(&profile);
    let mut obs = Observation::text(Stage::Coordinator, "model is at capacity", 1_000);
    obs.attempts = Attempts {
        enough_time_for_retry: true,
        ..Attempts::default()
    };
    for count in 0..3 {
        obs.attempts.capacity = count;
        assert_eq!(policy.decide(&obs).action, Action::Retry);
    }
    obs.attempts.capacity = 3;
    assert_eq!(policy.decide(&obs).action, Action::Fallback);
}
