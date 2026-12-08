use super::{Action, Decision, FailurePolicy, Kind, Observation, Rule, Stage, builtin, common};
use std::borrow::Cow;

pub(super) struct ClaudePolicy(pub Cow<'static, [Rule]>);

impl FailurePolicy for ClaudePolicy {
    fn rules(&self) -> &[Rule] {
        &self.0
    }

    fn classify_specific(&self, obs: &Observation<'_>) -> Option<Kind> {
        (obs.stage == Stage::AuthProbe && obs.payload["loggedIn"] == false)
            .then_some(Kind::SignedOut)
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
pub(crate) const CLAUDE_TRUST_REFUSED: &str = "failure.claude.trust_prompt";

/// The quota probe's already-approved trust interaction is bounded to two responses.
pub(crate) fn trust_answers(answers: u8) -> Action {
    if answers < 2 {
        Action::Retry
    } else {
        Action::Block
    }
}

fn screen(text: &str) -> Decision {
    builtin(crate::protocol::Provider::Claude).decide(&Observation::text(Stage::Terminal, text, 0))
}

pub fn claude_trust_prompt(text: &str) -> bool {
    screen(text).kind == Kind::TrustPrompt
}

pub fn claude_blocker(text: &str) -> Option<&'static str> {
    let decision = screen(text);
    matches!(decision.kind, Kind::SignedOut | Kind::FirstRunSetup)
        .then(|| crate::ui::messages::text(decision.message))
}

pub fn claude_signed_out(status: &[u8]) -> bool {
    serde_json::from_slice(status.trim_ascii()).is_ok_and(|payload| {
        let mut obs = Observation::text(Stage::AuthProbe, "", 0);
        obs.payload = &payload;
        builtin(crate::protocol::Provider::Claude).decide(&obs).kind == Kind::SignedOut
    })
}
