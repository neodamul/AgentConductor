use super::{Action, Decision, FailurePolicy, Kind, Observation, Rule, Stage, common};
use std::borrow::Cow;

pub(super) struct ClaudePolicy(pub Cow<'static, [Rule]>);

impl FailurePolicy for ClaudePolicy {
    fn rules(&self) -> &[Rule] {
        &self.0
    }

    fn classify_specific(&self, obs: &Observation<'_>) -> Option<Kind> {
        (obs.stage == Stage::AuthProbe).then(|| {
            if obs.payload["loggedIn"] == false {
                Kind::SignedOut
            } else {
                Kind::TaskFailure
            }
        })
    }

    fn action(&self, kind: Kind, obs: &Observation<'_>, reset: Option<i64>) -> Action {
        // The approved quota interaction may answer folder trust at most twice.
        if kind == Kind::TrustPrompt
            && obs.stage == Stage::Terminal
            && obs.attempts.trust_answers < 2
        {
            Action::Retry
        } else {
            common::action(kind, obs, reset)
        }
    }

    fn remedy(&self, kind: Kind) -> &'static str {
        match kind {
            Kind::SignedOut => CLAUDE_SIGNED_OUT,
            Kind::FirstRunSetup => "failure.claude.first_run_setup",
            Kind::TrustPrompt => CLAUDE_TRUST_REFUSED,
            _ => common::message(kind),
        }
    }
}

pub(crate) const CLAUDE_SIGNED_OUT: &str = "failure.claude.signed_out";
const CLAUDE_TRUST_REFUSED: &str = "failure.claude.trust_prompt";

pub(crate) fn auth_status(policy: &dyn FailurePolicy, status: &[u8]) -> Option<Decision> {
    let payload = serde_json::from_slice(status.trim_ascii()).ok()?;
    let mut obs = Observation::text(Stage::AuthProbe, "", 0);
    obs.payload = &payload;
    Some(policy.decide(&obs))
}
