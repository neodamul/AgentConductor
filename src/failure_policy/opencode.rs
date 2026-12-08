use super::{FailurePolicy, Kind, Rule, common};
use std::borrow::Cow;

pub(super) struct OpenCodePolicy(pub Cow<'static, [Rule]>);

impl FailurePolicy for OpenCodePolicy {
    fn rules(&self) -> &[Rule] {
        &self.0
    }

    fn remedy(&self, kind: Kind) -> &'static str {
        match kind {
            Kind::SignedOut => "failure.opencode.signed_out",
            _ => common::message(kind),
        }
    }
}

use super::{Decision, Observation, Stage, policy_for};
use crate::{agent_settings::RetryEvent, availability::Restriction, plan::AgentProfile};
use serde_json::Value;

pub(crate) struct RetrySequence {
    rule: RetryEvent,
    policy: Box<dyn FailurePolicy>,
    consecutive: usize,
}

impl RetrySequence {
    pub(crate) fn for_profile(profile: &AgentProfile) -> Option<Self> {
        let rule =
            crate::agent_settings::settings_for(profile.parser, profile.agent_settings.as_ref())
                .ok()??
                .retry_event?;
        Some(Self {
            rule,
            policy: policy_for(profile),
            consecutive: 0,
        })
    }

    pub(crate) fn decide(&mut self, event: &Value, now: i64) -> Option<Decision> {
        if event["type"].as_str() != Some(&self.rule.event_type) {
            return None;
        }
        let error = event
            .pointer(&self.rule.error_pointer)
            .unwrap_or(&Value::Null);
        let detail = error.to_string();
        let mut obs = Observation::text(Stage::Endpoint, &detail, now);
        obs.payload = error;
        let decision = self.policy.decide(&obs);
        // GitHub #1218: a quota or rate limit does not clear within the CLI's own retries; stop at the first one.
        if matches!(
            decision.kind,
            Kind::AccountQuota | Kind::SpendCap | Kind::RateLimit
        ) {
            self.reset();
            return Some(decision);
        }
        if decision.kind != Kind::Unreachable {
            self.reset();
            return None;
        }
        self.consecutive += 1;
        (self.consecutive >= self.rule.consecutive.max(1)).then_some(decision)
    }

    pub(crate) fn observe(&mut self, event: &Value, now: i64) -> Option<Restriction> {
        self.decide(event, now)?.restriction
    }

    pub(crate) fn reset(&mut self) {
        self.consecutive = 0;
    }
}
