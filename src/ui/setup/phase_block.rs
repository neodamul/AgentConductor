//! #1203: share retained-job checks between the updater and Phase continuation.
use super::*;
use crate::ui::update_guard::Blocker;
use serde_json::{Value, json};

impl Startup {
    pub(super) fn retained_phase_block(&self) -> Option<Value> {
        let blockers = self.live_job_blockers(&crate::ui::language::load(), "");
        let mut lines = Vec::new();
        let mut retained_jobs = Vec::new();
        for blocker in blockers {
            match blocker {
                Blocker::Active { what, .. } => lines.push(what),
                Blocker::Unknown { what, error } => lines.push(format!("{what}: {error}")),
                Blocker::Retained { job, error, digest } => {
                    lines.push(format!("{job}: {error}"));
                    retained_jobs.push(json!({"job":job,"digest":digest}));
                }
            }
        }
        (!lines.is_empty()).then(|| json!({
            "blocked": format!("{}\n{}", messages::text("native.phase_advance_blocked"), lines.join("\n")),
            "retained_jobs": retained_jobs,
        }))
    }

    pub(super) fn set_phase_block(&self, block: Option<(PathBuf, Value)>) {
        if let Ok(mut state) = self.phase_block.lock() {
            *state = block;
        }
    }

    pub(crate) fn phase_block_for(&self, run: &Path) -> Option<Value> {
        let state = self.phase_block.lock().ok()?;
        let (bound, block) = state.as_ref()?;
        (bound == run).then(|| block.clone())
    }

    pub(crate) fn recheck_phase_block(&self) {
        let run = self
            .phase_block
            .lock()
            .ok()
            .and_then(|state| state.as_ref().map(|(run, _)| run.clone()));
        if let Some(run) = run {
            let checked = self.retained_phase_block();
            if let Ok(mut state) = self.phase_block.lock()
                && state.as_ref().is_some_and(|(current, _)| *current == run)
            {
                *state = checked.map(|block| (run, block));
            }
        }
    }

    pub(super) fn stale_automatic_merge(&self, saved: &Saved, job: &Value) -> bool {
        job["state"] == "failed"
            && saved.job.as_ref().is_some_and(|stored| {
                stored.operation == "automatic_merge" && job["id"] == stored.id
            })
            && self
                .last_run(saved)
                .and_then(|run| workflow::load(&run).ok())
                .is_some_and(|report| report.state == "completed" && report.error.is_none())
    }
}
