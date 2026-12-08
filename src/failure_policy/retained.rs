use super::{Decision, Kind, Observation, Stage, common};
use crate::availability::Restriction;
use serde_json::Value;

pub fn fallback_due(r: &Restriction, now: i64) -> bool {
    !matches!(r.source.as_str(), "transient_capacity" | "manual_schedule")
        && r.available_at.is_none_or(|at| at > now)
}

pub fn fallback_reason(restriction: &Restriction) -> String {
    let text = restriction.reason.to_ascii_lowercase();
    if restriction.source == "unreachable" {
        "unreachable"
    } else if ["rate_limit", "rate limit", "429"]
        .iter()
        .any(|p| text.contains(p))
    {
        "rate_limit"
    } else if restriction.source == "transient_capacity"
        || ["unavailable", "overloaded", "503"]
            .iter()
            .any(|p| text.contains(p))
    {
        "unavailable"
    } else {
        "account_limit"
    }
    .into()
}

fn quota_window(value: &Value, now: i64) -> Option<Restriction> {
    if let Ok(r) = serde_json::from_value::<Restriction>(value["restriction"].clone())
        && r.observed_at <= now
        && now - r.observed_at <= 300
        && r.available_at.is_none_or(|at| at > now)
    {
        return Some(r);
    }
    if value["status"] != "available" {
        return None;
    }
    let empty: Vec<_> = value["windows"]
        .as_array()?
        .iter()
        .filter(|w| !w["label"].as_str().unwrap_or("").starts_with("seven_day_"))
        .filter(|w| w["remaining_percent"].as_f64().is_some_and(|n| n <= 0.0))
        .collect();
    if empty.is_empty() {
        return None;
    }
    let resets: Option<Vec<_>> = empty
        .iter()
        .map(|w| w["resets_at"].as_i64().filter(|at| *at > now))
        .collect();
    Some(Restriction {
        available_at: resets.and_then(|v| v.into_iter().max()),
        observed_at: value["observed_at"].as_i64()?,
        reason: "room.account_quota_exhausted".into(),
        source: "quota_observation".into(),
    })
}

fn individual_budget_limit(view: &serde_json::Value, now: i64) -> Option<Restriction> {
    if view["status"] != "available" {
        return None;
    }
    let budget = view["budgets"].as_array()?.iter().find(|budget| {
        budget["scope"] == "individual"
            && budget["unlimited"] == false
            && budget["remaining_percent"].as_f64() == Some(0.0)
    })?;
    Some(Restriction {
        observed_at: view["observed_at"].as_i64()?,
        available_at: budget["resets_at"].as_i64().filter(|reset| *reset > now),
        reason: "room.account_quota_exhausted".into(),
        source: "quota_observation".into(),
    })
}

pub(super) fn quota_decision(obs: &Observation<'_>) -> Decision {
    let restriction = quota_window(obs.payload, obs.observed_at).or_else(|| {
        (obs.stage == Stage::CoordinatorQuota)
            .then(|| individual_budget_limit(obs.payload, obs.observed_at))
            .flatten()
    });
    let kind = if restriction.is_some() {
        Kind::AccountQuota
    } else {
        Kind::TaskFailure
    };
    let reset = restriction.as_ref().and_then(|r| r.available_at);
    Decision {
        kind,
        action: common::action(kind, obs, reset),
        restriction,
        message: common::message(kind),
    }
}

pub fn quota_restriction(value: &Value, now: i64) -> Option<Restriction> {
    let mut obs = Observation::text(Stage::Quota, "", now);
    obs.payload = value;
    super::builtin(crate::protocol::Provider::Custom)
        .decide(&obs)
        .restriction
}
