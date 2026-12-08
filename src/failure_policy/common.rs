use super::reset::reset_time;
use super::{Action, Kind, Observation, Rule, Stage};
use crate::availability::Restriction;
use serde_json::Value;

// These values also apply to retained reports written before DD-232.
pub const TRANSIENT_RETRY_SECONDS: i64 = 60;
pub const UNREACHABLE_RETRY_SECONDS: i64 = 60;

pub(super) fn terminal_state(obs: &Observation<'_>) -> Option<Kind> {
    if obs.stopped {
        Some(Kind::Cancelled)
    } else if obs.timed_out {
        Some(Kind::Timeout)
    } else if obs.invalid_reply {
        Some(Kind::InvalidReply)
    } else if obs.stage == Stage::Lease {
        Some(if obs.text == crate::leases::CONTENTION {
            Kind::LeaseContention
        } else {
            Kind::TaskFailure
        })
    } else {
        None
    }
}

pub(super) fn status(value: &Value, statuses: &[i64]) -> bool {
    if statuses.is_empty() {
        return false;
    }
    match value {
        Value::Object(fields) => fields.iter().any(|(key, child)| {
            (matches!(
                key.as_str(),
                "status" | "status_code" | "api_error_status" | "statusCode" | "code"
            ) && child.as_i64().is_some_and(|n| statuses.contains(&n)))
                || status(child, statuses)
        }),
        Value::Array(values) => values.iter().any(|child| status(child, statuses)),
        _ => false,
    }
}

pub(super) fn structured(payload: &Value) -> Option<Kind> {
    if transport_error(payload) {
        Some(Kind::Unreachable)
    } else if payload["api_error"] == "usage_limit_reached"
        || payload["error"]["code"] == "usage_limit_reached"
        || payload["error"]["type"] == "usage_limit_reached"
    {
        Some(Kind::AccountQuota)
    } else if status(payload, &[429]) {
        Some(Kind::RateLimit)
    } else if status(payload, &[503]) {
        Some(Kind::Unavailable)
    } else {
        None
    }
}

pub(super) fn text_rule(rules: &[Rule], obs: &Observation<'_>) -> Option<Kind> {
    let evidence = format!("{} {}", obs.payload, obs.text).to_ascii_lowercase();
    rules
        .iter()
        .filter(|rule| rule.stage.is_none_or(|stage| stage == obs.stage))
        .find(|rule| {
            rule.any
                .iter()
                .any(|needle| !needle.is_empty() && evidence.contains(&needle.to_ascii_lowercase()))
        })
        .map(|rule| rule.kind)
}

pub(super) fn classify(obs: &Observation<'_>) -> Kind {
    let lower = format!("{} {}", obs.payload, obs.text).to_ascii_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| lower.contains(word));
    if has(&[
        "econnrefused",
        "enotfound",
        "ehostunreach",
        "network is unreachable",
        "connection refused",
        "could not resolve host",
        "couldn't resolve host",
        "failed to resolve",
        "name or service not known",
        "temporary failure in name resolution",
    ]) || lower.contains("etimedout")
        && lower
            .split(|c: char| !c.is_ascii_alphabetic())
            .any(|word| matches!(word, "connect" | "connecting"))
    {
        Kind::Unreachable
    // GitHub #1218: quota wording wins over capacity wording, so an exhausted account is never retried as momentary capacity.
    } else if has(&["spend cap"]) {
        Kind::SpendCap
    } else if has(&[
        "usage_limit",
        "usage limit",
        "hit your limit",
        "quota exceeded",
        "out of extra usage",
        "weekly limit",
        "daily limit",
    ]) {
        Kind::AccountQuota
    } else if has(&[
        "at capacity",
        "try a different model",
        "model is overloaded",
    ]) {
        Kind::TransientCapacity
    } else if has(&["rate_limit", "rate limit", "too many requests"]) {
        Kind::RateLimit
    } else if has(&[
        "overloaded",
        "temporarily unavailable",
        "service unavailable",
    ]) {
        Kind::Unavailable
    } else {
        Kind::TaskFailure
    }
}

pub(super) fn action(kind: Kind, obs: &Observation<'_>, reset: Option<i64>) -> Action {
    let a = obs.attempts;
    match kind {
        Kind::Unreachable
        | Kind::RateLimit
        | Kind::AccountQuota
        | Kind::SpendCap
        | Kind::Unavailable => reset.map_or(Action::Fallback, Action::WaitUntil),
        Kind::TransientCapacity if obs.stage == Stage::Coordinator => {
            if !a.timeout_retried && a.capacity < 3 && a.enough_time_for_retry {
                Action::Retry
            } else {
                Action::Fallback
            }
        }
        Kind::TransientCapacity => reset.map_or(Action::Fallback, Action::WaitUntil),
        Kind::SignedOut
        | Kind::FirstRunSetup
        | Kind::TrustPrompt
        | Kind::LeaseContention
        | Kind::AccountMode => Action::Block,
        Kind::Timeout
            if obs.stage == Stage::Coordinator && first_rewrite(a) && !a.valid_rewrite =>
        {
            Action::Retry
        }
        Kind::InvalidReply
            if obs.stage == Stage::Coordinator
                && !a.timeout_retried
                && !a.format_retried
                && obs.exit_code == Some(0) =>
        {
            Action::Retry
        }
        _ => Action::Fail,
    }
}

pub(crate) fn first_rewrite(a: super::Attempts) -> bool {
    a.goal_rewrite && !a.timeout_retried && !a.format_retried && a.capacity == 0
}

pub(super) fn message(kind: Kind) -> &'static str {
    match kind {
        Kind::Unreachable => "failure.common.unreachable",
        Kind::TransientCapacity => "failure.common.transient_capacity",
        Kind::RateLimit => "failure.common.rate_limit",
        Kind::AccountQuota => "failure.common.account_quota",
        Kind::SpendCap => "failure.common.spend_cap",
        Kind::Unavailable => "failure.common.unavailable",
        Kind::AccountMode => "failure.codex.account_mode",
        Kind::SignedOut => "failure.common.signed_out",
        Kind::FirstRunSetup => "failure.common.first_run_setup",
        Kind::TrustPrompt => "failure.common.trust_prompt",
        Kind::Timeout => "failure.common.timeout",
        Kind::InvalidReply => "failure.common.invalid_reply",
        Kind::LeaseContention => "failure.common.lease_contention",
        Kind::Cancelled => "failure.common.cancelled",
        Kind::TaskFailure => "failure.common.task_failure",
    }
}

pub(super) fn restriction(kind: Kind, obs: &Observation<'_>) -> Option<Restriction> {
    let observed_at = obs.observed_at;
    let (available_at, source) = match kind {
        Kind::Unreachable => (
            Some(observed_at.saturating_add(UNREACHABLE_RETRY_SECONDS)),
            "unreachable",
        ),
        Kind::TransientCapacity => (
            Some(observed_at.saturating_add(TRANSIENT_RETRY_SECONDS)),
            "transient_capacity",
        ),
        Kind::RateLimit | Kind::AccountQuota | Kind::SpendCap | Kind::Unavailable => {
            reset_time(obs)
        }
        _ => return None,
    };
    Some(Restriction {
        available_at,
        observed_at,
        source: source.into(),
        reason: if obs.payload["api_error"] == "usage_limit_reached" {
            "room.account_quota_exhausted".into()
        } else {
            obs.text.chars().take(2048).collect()
        },
    })
}

fn transport_error(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.iter().any(|(key, child)| {
            (key == "type" && child.as_str() == Some("provider.transport"))
                || transport_error(child)
        }),
        Value::Array(values) => values.iter().any(transport_error),
        _ => false,
    }
}
