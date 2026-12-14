//! GitHub #1114: a coalesced worker advances startup state from immutable observations.
use super::*;
use std::{
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Default)]
pub(super) struct Worker {
    tick: Mutex<Tick>,
}

#[derive(Default)]
struct Tick {
    last: Option<Instant>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Ok(tick) = self.tick.get_mut()
            && let Some(thread) = tick.thread.take()
        {
            let _ = thread.join();
        }
    }
}

impl Startup {
    pub(crate) fn request_advance(&self) {
        let Some(worker) = &self.advance_worker else {
            return;
        };
        let Ok(mut tick) = worker.tick.try_lock() else {
            return;
        };
        if tick
            .thread
            .as_ref()
            .is_some_and(|thread| !thread.is_finished())
            || tick
                .last
                .is_some_and(|last| last.elapsed() < Duration::from_millis(100))
        {
            return;
        }
        let Ok(saved) = self.saved.try_lock() else {
            return;
        };
        if saved.job.is_none()
            && saved.quota_job.is_none()
            && saved.chat_job.is_none()
            && saved.metadata_queue.is_empty()
            && saved.proposal.is_none()
            && !(saved.config.messenger.enabled && saved.config.messenger.conversation)
        {
            return;
        }
        drop(saved);
        let background = Startup {
            state: self.state.clone(),
            advance_worker: None,
        };
        if let Some(finished) = tick.thread.take() {
            let _ = finished.join();
        }
        tick.last = Some(Instant::now());
        match thread::Builder::new()
            .name("startup-advance".into())
            .spawn(move || {
                if let Err(error) = background.advance_once(|| {}) {
                    eprintln!("Startup state advancement failed: {error}");
                }
            }) {
            Ok(thread) => tick.thread = Some(thread),
            Err(error) => eprintln!("Cannot start startup advancement: {error}"),
        }
    }

    pub(super) fn advance_once(&self, before_observation: impl FnOnce()) -> Result<(), String> {
        let before = {
            let Ok(saved) = self.saved.try_lock() else {
                return Ok(());
            };
            saved.clone()
        };
        let job = self.job(&before)?;
        before_observation();
        let quota = self.observe_metadata(&before);
        let chat = self.chat_job(&before);
        let settlement = self.observe_settlement(&before, &job);
        let phase = if matches!(settlement, Ok(None)) {
            self.observe_phase(&before, &job)
        } else {
            Ok(None)
        };
        let stale_merge = self.stale_automatic_merge(&before, &job);
        let phase_block = match &phase {
            Ok(Some(super::phase_flow::PhaseAdvance::Blocked { run, block })) => {
                Some((run.clone(), block.clone()))
            }
            _ => None,
        };
        let Ok(mut saved) = self.saved.try_lock() else {
            return Ok(());
        };
        let Ok(_deletion) = self.goal_deletion.try_lock() else {
            return Ok(());
        };
        if !same_saved(&before, &saved)? {
            return Ok(());
        }
        let started = Instant::now();
        self.settle_failed_plan(&mut saved, &job)?;
        self.settle_failed_start(&mut saved, &job)?;
        if stale_merge {
            let mut next = saved.clone();
            next.job = None;
            self.store(&next)?;
            *saved = next;
        }
        if !self.broker.dir.join("phase-chain.stop").exists() {
            self.set_phase_block(phase_block.clone());
        }
        let settlement =
            settlement.and_then(|settlement| self.apply_settlement(&mut saved, settlement));
        if let Ok(mut error) = self.advance_error.lock() {
            *error = settlement
                .as_ref()
                .err()
                .and_then(|error| Some((job["id"].as_str()?.to_owned(), error.clone())));
        }
        let phase = phase.and_then(|phase| self.apply_phase(&mut saved, phase));
        let mut metadata_audit = None;
        let metadata = self.metadata_tick(&mut saved, quota, &mut metadata_audit);
        self.talk_tick(&mut saved, chat);
        let cleanup = (before.metadata_settled != saved.metadata_settled
            && saved.metadata_queue.is_empty())
        .then(|| saved.clone());
        drop(_deletion);
        drop(saved);
        crate::ui::diagnostics::step("advance_commit", started.elapsed());
        if let Some(audit) = metadata_audit
            && let Err(error) = audit.record(&self.broker.dir)
        {
            eprintln!("Metadata audit could not be persisted: {error}");
        }
        if let Some(cleanup) = cleanup
            && let Err(error) = self.trim_metadata_cache(&cleanup)
        {
            eprintln!("Metadata cache cleanup deferred: {error}");
        }
        if let Some((run, blocked)) = phase_block {
            workflow::record_phase_automation(
                &run,
                "blocked",
                None,
                blocked["blocked"].as_str().unwrap_or_default(),
            );
        }
        if let Ok(Some((run, next))) = &phase {
            workflow::record_phase_automation(
                run,
                "planning_next",
                Some(next),
                "Previous Phase merged and released the repository",
            );
        }
        settlement.and(phase.map(|_| ())).and(metadata)
    }
}

pub(super) fn same_saved(before: &Saved, after: &Saved) -> Result<bool, String> {
    Ok(
        serde_json::to_vec(before).map_err(|error| error.to_string())?
            == serde_json::to_vec(after).map_err(|error| error.to_string())?,
    )
}

impl std::ops::Deref for Startup {
    type Target = StartupState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/startup_advance.rs"]
mod tests;
