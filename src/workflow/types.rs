use super::*;

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DependencyContext {
    pub task: String,
    pub attempt: u32,
    pub snapshot: Option<String>,
    pub paths: Vec<String>,
    pub artifacts: PathBuf,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TaskReport {
    #[serde(default)]
    pub approval_epoch: u64,
    #[serde(default)]
    pub pending_tool: Option<crate::gates::ToolRequest>,
    #[serde(default)]
    pub tool_request: Option<String>,
    #[serde(default)]
    pub session_established: bool,
    #[serde(default)]
    pub feedback: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint_context: Option<crate::cooperative::Continuation>,
    #[serde(default)]
    pub dependencies: Vec<DependencyContext>,
    #[serde(default)]
    pub attempt: u32,
    #[serde(default)]
    pub restriction: Option<Restriction>,
    #[serde(default)]
    pub retry_not_before: i64,
    #[serde(default)]
    pub automatic_retries: u32,
    #[serde(default)]
    pub timeouts: u32,
    pub id: String,
    pub status: String,
    pub cwd: PathBuf,
    pub started_ms: Option<u128>,
    pub finished_ms: Option<u128>,
    pub session_id: Option<String>,
    pub error: Option<String>,
    pub base: String,
    pub snapshot: Option<Snapshot>,
    pub artifacts: PathBuf,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct TestReport {
    pub task: String,
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub termination_signal: Option<i32>,
    pub timed_out: bool,
    pub stdout: PathBuf,
    pub stderr: PathBuf,
    pub stdout_hash: String,
    pub stderr_hash: String,
    /// GitHub #730: how long the integration test ran, shown on the verify card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_ms: Option<u128>,
    /// SHA-256 of the evidence-bound coordinator acceptance for a zero-exit Red wrapper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub red_review_sha256: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct WorkspaceCheckpoint {
    pub cwd: PathBuf,
    pub head: String,
    pub tree: String,
    pub index_hash: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Report {
    #[serde(default)]
    pub folder: Option<crate::folder::Source>,
    #[serde(default)]
    pub account_restrictions: std::collections::BTreeMap<String, Restriction>,
    #[serde(default)]
    pub review_round: u32,
    #[serde(default)]
    pub latest_review: Option<crate::coordinator::ReviewProposal>,
    #[serde(default)]
    pub review_error: Option<String>,
    pub schema_version: u32,
    pub state: String,
    pub repo: PathBuf,
    pub base: String,
    pub branch: String,
    pub plan: Plan,
    pub tasks: Vec<TaskReport>,
    pub candidate: Option<Snapshot>,
    pub tests: Vec<TestReport>,
    pub diff_hash: Option<String>,
    pub error: Option<String>,
    pub verification_cwd: PathBuf,
    #[serde(default)]
    pub verification_attempt: u32,
    #[serde(default)]
    pub checkpoints: Vec<WorkspaceCheckpoint>,
}

impl Report {
    pub fn test_passed(&self, test: &TestReport) -> bool {
        self.plan
            .tasks
            .iter()
            .find(|task| task.id == test.task)
            .is_some_and(|task| {
                (task.test_passed(test.exit_code, test.timed_out, test.termination_signal)
                    && (!task.test_expect_failure || self.test_has_owned_changes(task)))
                    || (test.red_review_sha256.is_some() && self.zero_exit_red(test))
            })
    }

    pub(super) fn zero_exit_red(&self, test: &TestReport) -> bool {
        test.exit_code == Some(0)
            && !test.timed_out
            && test.termination_signal.is_none()
            && test.duration_ms.is_some()
            && self.plan.tasks.iter().any(|task| {
                task.id == test.task
                    && task.test_expect_failure
                    && self.test_has_owned_changes(task)
            })
    }

    fn test_has_owned_changes(&self, task: &crate::plan::Task) -> bool {
        self.candidate.as_ref().is_some_and(|candidate| {
            candidate.changed.iter().any(|path| {
                task.paths
                    .iter()
                    .any(|scope| crate::plan::overlaps(scope, path))
            })
        })
    }
}
