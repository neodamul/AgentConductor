//! One bounded metadata worker, with a small durable queue; no planning-slot lock.
use super::*;
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Pending {
    pub kind: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub recheck: bool,
}
impl Startup {
    pub(super) fn enqueue_metadata(
        &self,
        saved: &mut Saved,
        kind: &str,
        agent: &str,
        recheck: bool,
    ) -> Result<serde_json::Value, String> {
        let profile = saved
            .config
            .profiles
            .iter()
            .find(|p| p.id == agent)
            .ok_or(crate::ui::messages::text("native.unknown_agent"))?;
        match kind {
            "quota"
                if !matches!(
                    profile.parser,
                    crate::protocol::Provider::Claude | crate::protocol::Provider::Codex
                ) && profile.quota_command.is_none() =>
            {
                return Err(crate::ui::messages::text(
                    "native.quota_query_is_unsupported_for_this_agent",
                )
                .into());
            }
            // GitHub #1340: a custom agent's catalog job probes its hand-typed IDs.
            "catalog"
                if profile.parser == crate::protocol::Provider::Custom
                    && profile.model_discovery.is_none()
                    && !profile.catalog.as_ref().is_some_and(|c| {
                        c.origin == crate::plan::CatalogOrigin::Manual && !c.models.is_empty()
                    }) =>
            {
                return Err(crate::ui::messages::text(
                    "native.custom_agents_import_an_observed_catalog",
                )
                .into());
            }
            "catalog"
                if recheck
                    && (profile.parser != crate::protocol::Provider::Custom
                        || profile.model_discovery.is_some()) =>
            {
                return Err(crate::ui::messages::text(
                    "native.custom_agents_import_an_observed_catalog",
                )
                .into());
            }
            "quota" | "catalog" => (),
            _ => return Err(crate::ui::messages::text("native.unknown_metadata_query").into()),
        }
        let operation = format!("{kind}:{agent}");
        let job = self.present_metadata(saved)?;
        if job["state"] == "running" {
            if job["kind"] == operation {
                return Err(
                    crate::ui::messages::text("native.metadata_refresh_already_running").into(),
                );
            }
            if let Some(pending) = saved
                .metadata_queue
                .iter_mut()
                .find(|p| p.kind == kind && p.agent == agent)
            {
                if recheck && !pending.recheck {
                    pending.recheck = true;
                    self.store(saved)?;
                }
            } else {
                if saved.metadata_queue.len() >= 32 {
                    return Err(crate::ui::messages::text("native.metadata_queue_is_full").into());
                }
                saved.metadata_queue.push(Pending {
                    kind: kind.into(),
                    agent: agent.into(),
                    recheck,
                });
                self.store(saved)?;
            }
            return Ok(serde_json::json!({"queued":true}));
        }
        self.launch_metadata(
            saved,
            Pending {
                kind: kind.into(),
                agent: agent.into(),
                recheck,
            },
        )
    }
    fn launch_metadata(
        &self,
        saved: &mut Saved,
        pending: Pending,
    ) -> Result<serde_json::Value, String> {
        fs::create_dir_all(&self.quota_broker.dir).map_err(|e| e.to_string())?;
        let mut slot = self
            .quota_broker
            .job
            .lock()
            .map_err(|_| crate::ui::messages::text("native.metadata_job_state_poisoned"))?;
        let operation = format!("{}:{}", pending.kind, pending.agent);
        let mut input = None;
        let args = if pending.kind == "catalog" {
            let folder = self
                .quota_broker
                .dir
                .join(format!("catalog-{}", crate::native_guard::session_id()?));
            fs::create_dir(&folder).map_err(|e| e.to_string())?;
            let path = folder.join("profiles.json");
            write(&path, &saved.config.profiles)?;
            let args = vec![
                if pending.recheck {
                    "models-verify"
                } else {
                    "models-discover"
                }
                .into(),
                path.to_string_lossy().into(),
                pending.agent,
                folder.join("discovery").to_string_lossy().into(),
            ];
            input = Some(path);
            args
        } else {
            vec![
                "workspace-quota".into(),
                self.broker.dir.to_string_lossy().into(),
                pending.agent,
            ]
        };
        let result = match self.quota_broker.launch_locked(
            &operation,
            &args,
            &self.revision(saved)?,
            &mut slot,
        ) {
            Ok(result) => result,
            Err(error) => {
                if slot.as_ref().is_none_or(|job| job.finished)
                    && let Some(path) = &input
                    && let Some(folder) = path.parent()
                {
                    let _ = fs::remove_dir_all(folder);
                }
                return Err(error);
            }
        };
        saved.quota_job = Some(StoredJob {
            id: result["id"]
                .as_str()
                .ok_or(crate::ui::messages::text("native.missing_metadata_job_id"))?
                .into(),
            operation,
            started_ms: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_millis()
                .try_into()
                .map_err(|_| crate::ui::messages::text("native.clock_out_of_range"))?,
        });
        if let Some(path) = &input {
            write(
                &path
                    .parent()
                    .ok_or(crate::ui::messages::text("native.missing_catalog_folder"))?
                    .join("cache-owner.json"),
                &serde_json::json!({"job":saved.quota_job.as_ref().ok_or(crate::ui::messages::text("native.missing_metadata_job"))?.id}),
            )?;
        }
        saved.metadata_input = input;
        saved.metadata_settled = None;
        saved.metadata_error = None;
        self.store(saved)?;
        Ok(result)
    }
    pub(super) fn present_metadata(&self, saved: &Saved) -> Result<serde_json::Value, String> {
        let job = self.quota_job(saved);
        if let Some(error) = &saved.metadata_error
            && error["id"].as_str() == saved.quota_job.as_ref().map(|stored| stored.id.as_str())
            && !job.as_ref().is_ok_and(|job| job["state"] == "running")
        {
            return Ok(error.clone());
        }
        let mut job = job?;
        if matches!(
            job["state"].as_str(),
            Some("completed" | "failed" | "interrupted")
        ) && saved
            .quota_job
            .as_ref()
            .is_some_and(|stored| saved.metadata_settled.as_ref() != Some(&stored.id))
        {
            job["state"] = "running".into();
        }
        Ok(job)
    }

    pub(super) fn metadata_tick(
        &self,
        saved: &mut Saved,
        observation: Result<MetadataObservation, String>,
        audit: &mut Option<MetadataAudit>,
    ) -> Result<(), String> {
        if saved.metadata_queue.is_empty()
            && let Some(error) = &saved.metadata_error
            && error["id"].as_str() == saved.metadata_settled.as_deref()
        {
            return Ok(());
        }
        if let Err(error) =
            observation.and_then(|observed| self.metadata_step(saved, observed, audit))
        {
            let live = self
                .quota_broker
                .job
                .lock()
                .map(|slot| slot.as_ref().is_some_and(|job| !job.finished))
                .unwrap_or(true);
            let id = saved.quota_job.as_ref().map(|job| job.id.clone());
            if !live {
                saved.metadata_settled = id.clone();
            }
            saved.metadata_error = Some(serde_json::json!({
                "id": id,
                "kind": saved.quota_job.as_ref().map(|job| job.operation.clone()),
                "state": if live { "running" } else { "failed" },
                "error": error,
            }));
            *audit = Some(MetadataAudit::Failure(
                saved.metadata_error.clone().unwrap(),
            ));
            self.store(saved)?;
        }
        Ok(())
    }

    fn metadata_step(
        &self,
        saved: &mut Saved,
        observation: MetadataObservation,
        audit: &mut Option<MetadataAudit>,
    ) -> Result<(), String> {
        if observation.job["state"] == "running" {
            return Ok(());
        }
        if let Some(stored) = saved.quota_job.clone()
            && saved.metadata_settled.as_ref() != Some(&stored.id)
        {
            if let Some(catalog) = observation.catalog {
                self.apply_catalog(saved, catalog, audit)?;
            }
            saved.metadata_settled = Some(stored.id);
            saved.metadata_input = None;
            self.store(saved)?;
        }
        while !saved.metadata_queue.is_empty() {
            let next = saved.metadata_queue.remove(0);
            if !saved.config.profiles.iter().any(|p| p.id == next.agent) {
                self.store(saved)?;
                continue;
            }
            let operation = format!("{}:{}", next.kind, next.agent);
            self.launch_metadata(saved, next)
                .map_err(|e| format!("{operation} launch failed: {e}"))?;
            break;
        }
        Ok(())
    }
}

#[path = "metadata_observation.rs"]
mod observation;
pub(super) use observation::{MetadataAudit, MetadataObservation};

#[cfg(test)]
#[path = "../../../tests/unit/metadata_queue_boundaries.rs"]
mod boundary_tests;
