//! Runtime decisions shared by the coordinator, workers and probes (DD-232).
mod claude;
mod codex;
mod common;
mod custom;
mod opencode;
mod reset;
mod retained;

use crate::{agent_settings, availability::Restriction, plan::AgentProfile, protocol::Provider};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) use claude::{CLAUDE_SIGNED_OUT, CLAUDE_TRUST_REFUSED, trust_answers};
pub use claude::{claude_blocker, claude_signed_out, claude_trust_prompt};
pub(crate) use common::first_rewrite;
pub use common::{TRANSIENT_RETRY_SECONDS, UNREACHABLE_RETRY_SECONDS};
pub(crate) use opencode::RetrySequence;
pub use retained::{fallback_due, fallback_reason, quota_restriction};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Unreachable,
    TransientCapacity,
    RateLimit,
    AccountQuota,
    SpendCap,
    Unavailable,
    SignedOut,
    AccountMode,
    FirstRunSetup,
    TrustPrompt,
    Timeout,
    InvalidReply,
    LeaseContention,
    Cancelled,
    TaskFailure,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    #[default]
    Agent,
    Coordinator,
    Terminal,
    AuthProbe,
    Endpoint,
    Quota,
    CoordinatorQuota,
    Lease,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Retry,
    WaitUntil(i64),
    Fallback,
    Block,
    Fail,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Attempts {
    pub capacity: u8,
    pub timeout_retried: bool,
    pub format_retried: bool,
    pub goal_rewrite: bool,
    pub enough_time_for_retry: bool,
    pub valid_rewrite: bool,
}

pub struct Observation<'a> {
    pub stage: Stage,
    pub payload: &'a Value,
    pub text: &'a str,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    pub stopped: bool,
    pub invalid_reply: bool,
    pub attempts: Attempts,
    pub observed_at: i64,
}

impl<'a> Observation<'a> {
    pub fn text(stage: Stage, text: &'a str, observed_at: i64) -> Self {
        Self {
            stage,
            payload: &Value::Null,
            text,
            exit_code: None,
            timed_out: false,
            stopped: false,
            invalid_reply: false,
            attempts: Attempts::default(),
            observed_at,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Decision {
    pub kind: Kind,
    pub action: Action,
    pub restriction: Option<Restriction>,
    pub message: &'static str,
}

impl Decision {
    pub fn detail(&self, raw: &str) -> String {
        let message = crate::ui::messages::text(self.message);
        if raw.is_empty() {
            message.into()
        } else {
            format!("{message}\n{raw}")
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Rule {
    pub kind: Kind,
    pub stage: Option<Stage>,
    #[serde(default)]
    pub any: Vec<String>,
    #[serde(default)]
    pub status: Vec<i64>,
}

pub trait FailurePolicy: Send + Sync {
    fn rules(&self) -> &[Rule];

    fn read_plain_stdout(&self) -> bool {
        false
    }

    fn classify_specific(&self, _obs: &Observation<'_>) -> Option<Kind> {
        None
    }

    fn classify_common(&self, obs: &Observation<'_>) -> Kind {
        common::classify(obs)
    }

    fn action(&self, kind: Kind, obs: &Observation<'_>, reset: Option<i64>) -> Action {
        common::action(kind, obs, reset)
    }

    fn remedy(&self, kind: Kind) -> &'static str {
        common::message(kind)
    }

    fn decide(&self, obs: &Observation<'_>) -> Decision {
        if matches!(obs.stage, Stage::Quota | Stage::CoordinatorQuota) {
            return retained::quota_decision(obs);
        }
        let kind = common::terminal_state(obs)
            .or_else(|| self.classify_specific(obs))
            .or_else(|| {
                self.rules()
                    .iter()
                    .find(|rule| {
                        rule.stage.is_none_or(|stage| stage == obs.stage)
                            && common::status(obs.payload, &rule.status)
                    })
                    .map(|r| r.kind)
            })
            .or_else(|| common::structured(obs.payload))
            .or_else(|| common::text_rule(self.rules(), obs))
            .unwrap_or_else(|| self.classify_common(obs));
        let restriction = common::restriction(kind, obs);
        let reset = restriction.as_ref().and_then(|r| r.available_at);
        Decision {
            kind,
            action: self.action(kind, obs, reset),
            restriction,
            message: self.remedy(kind),
        }
    }
}

pub fn policy_for(profile: &AgentProfile) -> Box<dyn FailurePolicy> {
    let settings = profile.agent_settings.as_ref().and_then(|_| {
        agent_settings::settings_for(profile.parser, profile.agent_settings.as_ref())
            .ok()
            .flatten()
    });
    let rules = settings.map_or_else(
        || {
            agent_settings::preset(profile.parser)
                .map(|preset| std::borrow::Cow::Borrowed(preset.failures.as_slice()))
                .unwrap_or_default()
        },
        |settings| std::borrow::Cow::Owned(settings.failures),
    );
    policy(profile.parser, rules)
}

pub(crate) fn builtin(provider: Provider) -> Box<dyn FailurePolicy> {
    let rules = agent_settings::preset(provider).map_or(&[][..], |p| p.failures.as_slice());
    policy(provider, std::borrow::Cow::Borrowed(rules))
}

fn policy(provider: Provider, rules: std::borrow::Cow<'static, [Rule]>) -> Box<dyn FailurePolicy> {
    match provider {
        Provider::Claude => Box::new(claude::ClaudePolicy(rules)),
        Provider::Codex => Box::new(codex::CodexPolicy(rules)),
        Provider::OpenCode => Box::new(opencode::OpenCodePolicy(rules)),
        Provider::Custom => Box::new(custom::CustomPolicy(rules)),
    }
}

pub fn lease_contention(error: &str) -> bool {
    custom::CustomPolicy(Default::default())
        .decide(&Observation::text(Stage::Lease, error, 0))
        .kind
        == Kind::LeaseContention
}
