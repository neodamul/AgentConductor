//! GitHub #1232: a call the CLI refused for permission reasons reaches the operator as an approval request.
use super::*;

/// Marks requests raised from a CLI permission denial, so only an approved one switches the attempt.
pub(in crate::workflow) const DENIAL_REASON: &str =
    "The CLI refused this call for permission reasons";

/// The first refused call of a full-access Claude task, when AgentConductor's guard leaves it to a human.
/// Read from the CLI's own stdout: the normalized event log never keeps the refused tool input.
pub(super) fn request(
    agent: &AgentProfile,
    stdout: &Path,
    cwd: &Path,
    paths: &[String],
) -> Option<crate::gates::ToolRequest> {
    if agent.parser != crate::protocol::Provider::Claude || agent.permission_mode != "full_access" {
        return None;
    }
    use std::io::BufRead;
    let file = fs::File::open(stdout).ok()?;
    // shortcut: scans the whole spool (bounded per line), fine for one task's output; index the result offset if spools grow large.
    let result = std::io::BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .filter(|line| line.len() <= 1024 * 1024 && line.contains("permission_denials"))
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(&line).ok())
        .filter(|v| v["type"] == "result")
        .last()?;
    let denial = result["permission_denials"].as_array()?.first()?;
    let tool = denial["tool_name"].as_str()?.to_string();
    let input = denial.get("tool_input").filter(|v| v.is_object())?.clone();
    // A call the guard allows or forbids on its own is not a human decision.
    let policy = crate::guard::Policy::new(cwd, paths).ok()?;
    (policy.classify(&tool, &input).ok()? == crate::guard::Disposition::Human).then(|| {
        crate::gates::ToolRequest {
            tool,
            input,
            reason: DENIAL_REASON.into(),
        }
    })
}

/// After Allow, the attempt runs through the guarded callback (the pinned template) with the approved receipt;
/// the run's pinned profile is unchanged.
pub(super) fn guarded_after_approval(agent: AgentProfile, report: &TaskReport) -> AgentProfile {
    if agent.parser != crate::protocol::Provider::Claude || agent.permission_mode != "full_access" {
        return agent;
    }
    let approved = report.tool_request.as_deref().and_then(|id| {
        crate::gates::Ledger::open(&report.artifacts.parent()?.join("state.sqlite"))
            .ok()?
            .receipt(id)
            .ok()?
    });
    if !approved.is_some_and(|r| r.status == "approved" && r.request.reason == DENIAL_REASON) {
        return agent;
    }
    let Ok(template) =
        crate::adapters::invocation(crate::protocol::Provider::Claude, None, "{task_file}")
    else {
        return agent;
    };
    let mut guarded = agent;
    guarded.args = template.args;
    guarded.permission_mode = "native_callback".into();
    if crate::native_guard::validate(&guarded).is_err() {
        guarded.permission_mode = "full_access".into();
    }
    guarded
}

#[cfg(test)]
#[path = "../../../tests/unit/permission_denial_boundary.rs"]
mod boundary_tests;
