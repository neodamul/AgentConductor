use super::{FailurePolicy, Kind, Observation, Rule, common};
use std::borrow::Cow;

pub(super) struct CodexPolicy(pub Cow<'static, [Rule]>);

impl FailurePolicy for CodexPolicy {
    fn rules(&self) -> &[Rule] {
        &self.0
    }

    fn classify_specific(&self, obs: &Observation<'_>) -> Option<Kind> {
        [
            "/codex_error_info",
            "/error/codex_error_info",
            "/error/codexErrorInfo",
        ]
        .into_iter()
        .any(|p| {
            matches!(
                obs.payload.pointer(p).and_then(serde_json::Value::as_str),
                Some("usage_limit_exceeded" | "usageLimitExceeded")
            )
        })
        .then_some(Kind::AccountQuota)
    }

    fn remedy(&self, kind: Kind) -> &'static str {
        match kind {
            Kind::SignedOut => "failure.codex.signed_out",
            _ => common::message(kind),
        }
    }
}
