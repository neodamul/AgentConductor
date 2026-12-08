use super::Observation;
use crate::availability::parse_time;
use serde_json::Value;

pub(super) fn reset_time(obs: &Observation<'_>) -> (Option<i64>, &'static str) {
    fn collect(value: &Value, now: i64, times: &mut Vec<i64>) {
        match value {
            Value::Object(fields) => {
                if fields
                    .get("usedPercent")
                    .or_else(|| fields.get("used_percent"))
                    .and_then(Value::as_f64)
                    .is_some_and(|n| n < 100.0)
                {
                    return;
                }
                for (key, value) in fields {
                    if matches!(
                        key.as_str(),
                        "resetsAt" | "resets_at" | "reset_at" | "available_at" | "retry_at"
                    ) {
                        if let Some(t) = value
                            .as_i64()
                            .filter(|t| *t > 0)
                            .or_else(|| value.as_str().and_then(|s| parse_time(s).ok()))
                        {
                            times.push(t);
                        }
                    } else if matches!(key.as_str(), "retry_after" | "retryAfterSeconds") {
                        if let Some(t) = value
                            .as_i64()
                            .filter(|t| *t >= 0)
                            .and_then(|t| now.checked_add(t))
                        {
                            times.push(t);
                        }
                    } else {
                        collect(value, now, times);
                    }
                }
            }
            Value::Array(values) => {
                for value in values {
                    collect(value, now, times);
                }
            }
            _ => {}
        }
    }
    let payload = obs.payload;
    let observed_at = obs.observed_at;
    let mut times = vec![];
    collect(payload, observed_at, &mut times);
    let mut source = "structured_reset";
    if times.is_empty() {
        source = "explicit_message_time";
        for token in obs
            .text
            .split_whitespace()
            .chain(payload.to_string().split_whitespace())
        {
            if let Ok(time) = parse_time(token.trim_matches(|c: char| {
                matches!(
                    c,
                    '"' | ',' | '.' | ';' | '(' | ')' | '\\' | '{' | '}' | '[' | ']'
                )
            })) {
                times.push(time);
            }
        }
    }
    let available_at = times.into_iter().max();
    (
        available_at,
        if available_at.is_some() {
            source
        } else {
            "manual_required"
        },
    )
}
