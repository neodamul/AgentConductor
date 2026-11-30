use super::*;
use serde_json::{Value, json};

pub(in crate::workflow) enum TransferCause<'a> {
    Manual(&'static str),
    Quota(&'a crate::availability::Restriction),
    Handoff(Option<String>),
}

impl TransferCause<'_> {
    pub(super) fn record(self, store: &mut Store, mut payload: Value) -> Result<(), String> {
        let note = match self {
            Self::Manual(note) => note,
            Self::Quota(restriction) => {
                payload["trigger"] = "quota_fallback".into();
                payload["restriction"] = json!({
                    "reason": restriction.reason,
                    "source": restriction.source,
                    "available_at": restriction.available_at,
                });
                "Reviewed fallback transferred a restricted role; target uses a new provider session"
            }
            Self::Handoff(summary) => {
                payload["trigger"] = "handoff".into();
                payload["handoff_summary"] = json!(summary);
                "Completed checkpoint handoff transferred to the reviewed fallback; target uses a new provider session"
            }
        };
        store.record("handoff", &payload, note)
    }
}

/// The exiting worker has already validated the directive and its attempt.
pub(super) fn completed_summary(store: &Store, report: &Report, index: usize) -> Option<String> {
    let task = &report.tasks[index];
    let agent = &report.plan.tasks[index].agent;
    let session = task.session_id.as_deref()?;
    store
        .audit_of(&["cooperative_exit"], 256)
        .ok()?
        .into_iter()
        .rev()
        .find_map(|record| {
            let payload = &record["payload"];
            let directive = &payload["directive"];
            let address = &directive["address"];
            if payload["process_quiescent"] != true
                || directive["action"] != "handoff"
                || directive["state"] != "completed"
                || address["agent"] != agent.as_str()
                || address["task"] != task.id.as_str()
                || address["attempt"] != task.attempt
                || address["session_id"] != session
            {
                return None;
            }
            let reason = directive["acknowledgments"]
                .as_array()?
                .iter()
                .rev()
                .find(|ack| ack["state"] == "completed")?["reason"]
                .as_str()?
                .trim();
            (!reason.is_empty()).then(|| reason.chars().take(512).collect())
        })
}
