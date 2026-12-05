//! GitHub #331: what in this workspace stops an app update, as named work and not as one refusal.
use super::*;
use crate::ui::update_guard::{Blocker, blocks_update, job_label};

impl Startup {
    pub(crate) fn update_blockers(&self) -> Vec<Blocker> {
        let saved = match self.saved.lock() {
            Ok(saved) => saved,
            Err(_) => {
                return vec![Blocker::Unknown {
                    what: "workspace settings".into(),
                    error: messages::text("native.startup_settings_poisoned").into(),
                }];
            }
        };
        let workspace = if saved.config.name.trim().is_empty() {
            self.broker.dir.display().to_string()
        } else {
            saved.config.name.clone()
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        let language = crate::ui::language::load();
        let mut out = Vec::new();
        for (job, default_kind) in [
            (self.job(&saved), "plan"),
            (self.quota_job(&saved), "quota"),
            (self.chat_job(&saved), "chat"),
        ] {
            match job {
                Ok(job)
                    if job["state"] == "running"
                        && blocks_update(job["kind"].as_str().unwrap_or(default_kind)) =>
                {
                    out.push(Blocker::Active {
                        workspace: workspace.clone(),
                        what: job_label(&language, job["kind"].as_str().unwrap_or(default_kind)),
                        elapsed_ms: job["started_ms"].as_u64().map(|at| now.saturating_sub(at)),
                    })
                }
                Ok(_) => {}
                Err(error) => out.push(Blocker::Unknown {
                    what: format!("{workspace}: {}", job_label(&language, default_kind)),
                    error,
                }),
            }
        }
        drop(saved);
        out.extend(self.live_job_blockers(&language, &workspace));
        out
    }

    /// The retained startup jobs whose process is still there (running work), apart from ones that
    /// cannot be read or proven gone (a failed check).
    fn live_job_blockers(&self, language: &str, workspace: &str) -> Vec<Blocker> {
        let entries = match fs::read_dir(&self.broker.dir) {
            Ok(entries) => entries,
            Err(e) => {
                return vec![Blocker::Unknown {
                    what: self.broker.dir.display().to_string(),
                    error: e.to_string(),
                }];
            }
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("coordinator-ui-") {
                continue;
            }
            if let Some(blocker) = self.retained_update_blocker(&name, language, workspace) {
                out.push(blocker);
            }
        }
        out
    }

    pub(crate) fn discard_update_job(&self, job: &str, digest: &str) -> Result<(), String> {
        let refused = || messages::text("native.update_discard_refused").to_string();
        let Some(id) = job.strip_prefix("coordinator-ui-") else {
            return Err(refused());
        };
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(refused());
        }
        let _saved = self.saved.lock().map_err(|_| refused())?;
        let slot = self.broker.lock_job()?;
        if slot
            .as_ref()
            .is_some_and(|current| current.id == id && !current.finished)
        {
            return Err(refused());
        }
        match self.retained_update_blocker(job, "", "") {
            Some(Blocker::Retained {
                digest: current, ..
            }) if current == digest => write(
                &self
                    .update_job_path(job)?
                    .with_file_name("update-discard.json"),
                &digest,
            ),
            _ => Err(refused()),
        }
    }

    fn update_job_path(&self, job: &str) -> Result<PathBuf, String> {
        let dir = self.broker.dir.join(job);
        let process = dir.join("process");
        let owner = process.join("owner.json");
        for (path, file) in [(&dir, false), (&process, false), (&owner, true)] {
            let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
            if !crate::folder::ordinary(&meta)
                || (if file {
                    !meta.is_file()
                } else {
                    !meta.is_dir()
                })
            {
                return Err(messages::text("native.artifact_alias_refused").into());
            }
        }
        Ok(owner)
    }

    fn retained_update_blocker(
        &self,
        job: &str,
        language: &str,
        workspace: &str,
    ) -> Option<Blocker> {
        let unknown = |error| Blocker::Unknown {
            what: job.into(),
            error,
        };
        let path = match self.update_job_path(job) {
            Ok(path) => path,
            Err(error) => return Some(unknown(error)),
        };
        let (owner, raw): (crate::process::Ownership, _) = match bytes(&path).and_then(|raw| {
            serde_json::from_slice(&raw)
                .map(|owner| (owner, raw))
                .map_err(|e| e.to_string())
        }) {
            Ok(pair) => pair,
            Err(error) => return Some(unknown(error)),
        };
        let terminal = owner.phase == "terminal";
        // The broker writes the exit result after reaping the original child. A reused PID is unrelated.
        if terminal
            && (owner.exit_code.is_some() || owner.termination_signal.is_some())
            && owner.pid.is_some_and(|id| id > 0 && id <= i32::MAX as u32)
            && owner.process_group == owner.pid.map(|id| id as i32)
        {
            return None;
        }
        let error = owner.ensure_startup_quiescent_at(&path).err()?;
        if error.contains("still present") {
            return Some(Blocker::Active {
                workspace: workspace.into(),
                what: format!("{} ({job})", job_label(language, "start")),
                elapsed_ms: None,
            });
        }
        if !terminal {
            return Some(unknown(error));
        }
        let digest = workflow::digest(&raw);
        if read::<String>(&path.with_file_name("update-discard.json"))
            .ok()
            .as_ref()
            == Some(&digest)
        {
            return None;
        }
        Some(Blocker::Retained {
            job: job.into(),
            error,
            digest,
        })
    }
}
