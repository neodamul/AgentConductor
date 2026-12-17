use crate::{
    adapters::{self, InputMode},
    plan::AgentProfile,
    process::{self, ProcessSpec},
};
use serde_json::Value;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Accept,
    Revise,
    Blocked,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    pub task: String,
    pub feedback: String,
    /// A replacement test command, only when the evidence shows the planned one cannot work
    /// in this project (for example git in a folder that is not a Git repository).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_command: Option<Vec<String>>,
    /// #149: typed amendments, validated against the plan before they are applied.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_paths: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_dependencies: Vec<String>,
    /// GitHub #1343: the coordinator judged this lesson useful to every workspace and agent, so it is promoted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub share_app_wide: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewProposal {
    pub verdict: Verdict,
    pub summary: String,
    pub evidence: Vec<String>,
    pub revisions: Vec<Revision>,
}

impl ReviewProposal {
    pub fn validate(
        &self,
        tasks: &[String],
        evidence: &[String],
        verified: bool,
    ) -> Result<(), String> {
        if self.summary.trim().is_empty() || self.summary.len() > 8192 {
            return Err("review summary must contain 1..8192 bytes".into());
        }
        if self.evidence.is_empty()
            || self.evidence.len() > 12
            || self.evidence.iter().any(|id| !evidence.contains(id))
        {
            return Err("review must cite known evidence IDs".into());
        }
        if self.revisions.len() > 3 {
            return Err("review can revise at most three existing tasks".into());
        }
        let mut used = std::collections::HashSet::new();
        for revision in &self.revisions {
            if !tasks.contains(&revision.task)
                || !used.insert(&revision.task)
                || revision.feedback.trim().is_empty()
                || revision.feedback.len() > 16 * 1024
            {
                return Err("invalid, duplicate or unknown review task/feedback".into());
            }
            if !crate::workflow::guardrail::bounded(&revision.add_paths, &revision.add_dependencies)
            {
                return Err(
                    "an amendment adds at most eight bounded paths and dependencies".into(),
                );
            }
            if let Some(command) = &revision.test_command
                && (command.is_empty()
                    || command.len() > 32
                    || command[0].trim().is_empty()
                    || command.iter().any(|a| a.len() > 4096 || a.contains('\0')))
            {
                return Err(
                    "a revised test command needs an executable and bounded arguments".into(),
                );
            }
        }
        match self.verdict {
            Verdict::Accept if !verified || !self.revisions.is_empty() => Err(
                "accept requires a verified candidate and no revisions; it is not human approval"
                    .into(),
            ),
            Verdict::Revise if self.revisions.is_empty() => {
                Err("revise requires at least one task revision".into())
            }
            Verdict::Blocked if !self.revisions.is_empty() => {
                Err("blocked cannot automatically revise tasks".into())
            }
            _ => Ok(()),
        }
    }
}

/// The last `limit` bytes of a log, as text (empty when unreadable).
fn log_tail(path: &Path, limit: u64) -> String {
    use std::io::{Seek, SeekFrom};
    let Ok(mut file) = fs::File::open(path) else {
        return String::new();
    };
    let len = file.metadata().map_or(0, |m| m.len());
    let _ = file.seek(SeekFrom::Start(len.saturating_sub(limit)));
    let mut bytes = vec![];
    let _ = file.take(limit).read_to_end(&mut bytes);
    // GitHub #1235: a tail cut inside a multi-byte character starts at the next whole character.
    let start = if len > limit {
        bytes
            .iter()
            .position(|b| b & 0xC0 != 0x80)
            .unwrap_or(bytes.len())
    } else {
        0
    };
    String::from_utf8_lossy(&bytes[start..]).trim().to_string()
}

/// GitHub #341: the end of what a CLI printed, stdout and stderr labeled apart, for a failure that stopped reading it.
pub fn output_excerpt(stdout: &Path, stderr: &Path) -> String {
    crate::ui::failure_output::failure_output(&log_tail(stderr, 1500), &log_tail(stdout, 1500))
}

/// Why a coordinator process failed: its status and the end of its own output, so the
/// operator sees the cause instead of only "logs retained".
pub fn failure(label: &str, result: &process::ProcessResult) -> String {
    let status = if result.stopped {
        "stopped".to_string()
    } else if result.timed_out {
        "timed out".to_string()
    } else {
        format!(
            "exit code {}",
            result.exit_code.map_or("none".into(), |c| c.to_string())
        )
    };
    // GitHub #337: both streams, because a CLI may log unrelated errors on stderr and the real rejection on stdout.
    let detail = crate::ui::failure_output::failure_output(
        &log_tail(&result.stderr, 1500),
        &log_tail(&result.stdout, 1500),
    );
    let logs = result.stdout.parent().unwrap_or(Path::new("")).display();
    if detail.is_empty() {
        format!("{label} failed ({status}); logs: {logs}")
    } else {
        format!("{label} failed ({status}): {detail}\nlogs: {logs}")
    }
}

mod args;
mod document;
pub mod fallback;
pub use args::{planning_args, read_only_args};
pub(crate) use document::event_error;
pub use document::{read_document, read_profile_document};

mod endpoint_retry;
mod invoke;
pub(crate) use endpoint_retry::watch_endpoint_retries;
pub(crate) use invoke::JsonRun;
use invoke::run_json_attempt;
pub use invoke::{run_json, run_json_within};

pub(crate) async fn run_goal_rewrite(
    profile: &AgentProfile,
    cwd: &Path,
    dir: &Path,
    prompt: &str,
    timeout: Duration,
) -> Result<Value, String> {
    run_json_attempt(
        profile,
        JsonRun {
            cwd,
            dir,
            prompt,
            field: "optimized",
            stop_file: None,
            timeout,
        },
        None,
        true,
    )
    .await
}

#[cfg(test)]
#[path = "../tests/unit/goal_rewrite.rs"]
mod goal_rewrite_tests;
