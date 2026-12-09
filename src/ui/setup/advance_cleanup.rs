//! Reserve verified disposable caches while settings are stable. Remove them after releasing the lock.
use super::*;

impl Startup {
    pub(super) fn trim_metadata_cache(&self, observed: &Saved) -> Result<(), String> {
        if !observed.metadata_queue.is_empty()
            || self.job(observed)?["state"] == "running"
            || self.quota_job(observed)?["state"] == "running"
            || self.chat_job(observed)?["state"] == "running"
            || self.ensure_no_live_jobs().is_err()
        {
            return Ok(());
        }
        let candidates = crate::ui::cache::automatic_candidates(
            &self.broker.dir,
            &self.cache_protected(observed)?,
        )?;
        if candidates.is_empty() {
            return Ok(());
        }
        let Ok(saved) = self.saved.try_lock() else {
            return Ok(());
        };
        let Ok(_deletion) = self.goal_deletion.try_lock() else {
            return Ok(());
        };
        if !advance::same_saved(observed, &saved)? {
            return Ok(());
        }
        let trash = self.broker.dir.join(format!(
            "metadata-trash-{}",
            crate::native_guard::session_id()?
        ));
        fs::create_dir(&trash).map_err(|error| error.to_string())?;
        let mut count = 0;
        let mut bytes = 0;
        for (index, entry) in candidates.into_iter().enumerate() {
            // Paths contain only completed, verified metadata jobs. Atomic rename
            // takes them out of the set that a future workspace save could adopt.
            if fs::rename(&entry.path, trash.join(index.to_string())).is_ok() {
                bytes += entry.bytes;
                count += 1;
            }
        }
        drop(_deletion);
        drop(saved);
        fs::remove_dir_all(&trash).map_err(|error| error.to_string())?;
        if count > 0 {
            crate::state::Store::open(self.broker.dir.join("state.sqlite"))?.record(
                "cache_cleanup",
                &serde_json::json!({"removed":count,"bytes":bytes}),
                messages::text(
                    "native.removed_disposable_metadata_cache_reviewed_evidence_retained",
                ),
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/cache_compaction.rs"]
mod tests;
