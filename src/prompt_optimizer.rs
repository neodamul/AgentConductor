//! Goal rewriting with the bundled `prompt-optimizer` skill (GitHub #180, DD-188). The
//! planning coordinator rewrites supplied text and returns a proposal; the
//! operator decides whether it replaces the goal. The skill text is vendored unmodified under
//! `third_party/prompt-optimizer` (Apache-2.0, getsentry/skills).
use crate::{coordinator, plan::AgentProfile};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::Path, time::Duration};

pub const MAX_GOAL_BYTES: usize = 8 * 1024;
const MAX_OPTIMIZED_BYTES: usize = 16 * 1024;
const MAX_CHANGES: usize = 12;
const MAX_QUESTIONS: usize = 8;
const MAX_NOTE_CHARS: usize = 400;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Proposal {
    pub optimized: String,
    pub changes: Vec<String>,
    pub questions: Vec<String>,
}

/// The coordinator prompt for one goal, optionally clarified by operator answers.
pub fn build_prompt(goal: &str, language: &str) -> Result<String, String> {
    build_prompt_with_answers(goal, language, "")
}

pub fn build_prompt_with_answers(
    goal: &str,
    language: &str,
    answers: &str,
) -> Result<String, String> {
    if answers.len() > MAX_GOAL_BYTES {
        return Err("clarification answers exceed 8192 bytes".into());
    }
    let clarification = if answers.trim().is_empty() {
        String::new()
    } else {
        format!(
            "## Operator clarification answers\n\n{}\n\n",
            answers.trim()
        )
    };
    let goal = goal.trim();
    let limit = if clarification.is_empty() {
        MAX_GOAL_BYTES
    } else {
        MAX_OPTIMIZED_BYTES
    };
    if goal.is_empty() || goal.len() > limit {
        return Err(format!("the goal needs 1..{limit} bytes of text"));
    }
    // GitHub #211: Document (goal and answers), Task (rewrite guidance), Format (answer shape).
    Ok(format!(
        "# Document\n\n\
## Goal to rewrite\n\n{goal}\n\n\
{clarification}# Task\n\nYou are the planning coordinator of AgentConductor. The operator wrote the goal above \
for a team of coding agents. Rewrite it using the bundled prompt-optimizer guidance below.\n\n\
Rules:\n\
- Do not use tools. Work only from the supplied goal and operator answers. Do not inspect \
files, list the project, fetch references, or run commands.\n\
- State the objective, scope, constraints, expected deliverables and checkable success criteria \
when the supplied text supports them. Keep instructions short and avoid repeating requirements.\n\
- Incorporate the operator clarification answers when present; ask only about unresolved ambiguity.\n\
- Keep document references exactly as written, such as [Jira:KEY-123] and [Confluence:123456].\n\
- Keep the operator's intent, scope and wording of names, commands and paths. Do not invent \
requirements; when something is missing, ask in `questions` instead.\n\
- Do not claim measured results or run the skill's eval loop.\n\n\
Rewrite this goal.\n\n\
# Format\n\n\
- The optimized goal stays in the language of the original goal. Reply in {language} for \
`changes` and `questions`.\n\
- Output one JSON object only: {{\"optimized\": \"<the rewritten goal>\", \"changes\": \
[\"<short statement of what changed and why>\"], \"questions\": [\"<what the operator should \
confirm>\"]}}.\n"
    ))
}

fn clip(text: &str, max_bytes: usize) -> &str {
    let mut end = text.len().min(max_bytes);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

fn notes(value: &Value, limit: usize) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .take(limit)
        .map(|t| match t.char_indices().nth(MAX_NOTE_CHARS) {
            Some((end, _)) => format!("{}…", &t[..end]),
            None => t.to_owned(),
        })
        .collect()
}

/// The coordinator's JSON reply as a bounded proposal.
pub fn proposal_from(reply: &Value) -> Result<Proposal, String> {
    let optimized = reply["optimized"]
        .as_str()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or("the coordinator reply has no optimized goal")?;
    Ok(Proposal {
        // GitHub #1018: a rewrite that drops the brackets keeps the reference format the dialog writes.
        optimized: crate::ui::source_references::canonical(clip(optimized, MAX_OPTIMIZED_BYTES)),
        changes: notes(&reply["changes"], MAX_CHANGES),
        questions: notes(&reply["questions"], MAX_QUESTIONS),
    })
}

/// Asks the coordinator in the project folder; `dir` must not exist yet.
pub async fn optimize(
    profile: &AgentProfile,
    project: &Path,
    dir: &Path,
    goal: &str,
    language: &str,
    answers: &str,
) -> Result<Proposal, String> {
    let prompt = build_prompt_with_answers(goal, language, answers)?;
    let reply =
        coordinator::run_goal_rewrite(profile, project, dir, &prompt, Duration::from_secs(300))
            .await?;
    proposal_from(&reply)
}
