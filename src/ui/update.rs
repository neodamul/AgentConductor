//! DD-135: update requests from the page. Installing ends this process, and with it every
//! worker the app started, so it is refused while any run or app job is active.
use super::*;

const ACTIVITY_DETAILS_KEY: &str = "activity_log_details";

impl Room {
    pub(super) fn update(&self, kind: &str) -> Result<serde_json::Value, String> {
        match kind {
            "check_update" => crate::update::check_async(),
            "apply_update" => {
                if let Some(blocked) = self.update_blocked() {
                    return Ok(blocked);
                }
                crate::update::apply_async()?;
            }
            _ => {}
        }
        Ok(crate::update::status())
    }

    pub(super) fn update_source(request: &serde_json::Value) -> Result<serde_json::Value, String> {
        if request["kind"] == "set_update_settings" {
            crate::update_source::save(request["repository"].as_str().unwrap_or_default())?;
            if let Some(channel) = request["channel"].as_str() {
                crate::update_source::save_channel(channel)?;
            }
            // GitHub #1033: the tool check timeout is saved with the rest of Settings.
            if let Some(seconds) = request.get("verifier_timeout") {
                let seconds = seconds.as_u64().unwrap_or(0);
                crate::workflow::save_verifier_timeout(seconds)?;
            }
            // GitHub #1219: the activity log shows details unless the operator switches them off.
            if let Some(details) = request["activity_details"].as_bool() {
                crate::ui::language::store(
                    ACTIVITY_DETAILS_KEY,
                    if details { "on" } else { "off" },
                )?;
            }
        }
        let mut settings = crate::update_source::settings();
        settings["verifier_timeout"] = crate::workflow::verifier_timeout().into();
        settings["activity_details"] =
            (crate::ui::language::stored_text(ACTIVITY_DETAILS_KEY).as_deref() != Some("off"))
                .into();
        Ok(settings)
    }

    /// GitHub #331: running work (workspace, kind, time) and failed checks are named apart; a run
    /// whose coordinator is gone does not count.
    pub(super) fn update_blocked(&self) -> Option<serde_json::Value> {
        use crate::ui::update_guard::{Blocker, blocks_update, job_label, message, run_blocker};
        let language = crate::ui::language::load();
        let mut blockers = Vec::new();
        match self.surface() {
            Ok(Some(startup)) => blockers.extend(startup.update_blockers()),
            Ok(None) => {}
            Err(error) => blockers.push(Blocker::Unknown {
                what: "workspace".into(),
                error,
            }),
        }
        match self.controller.lock() {
            Ok(slot) => {
                if let Some(controller) = slot.clone() {
                    match controller.poll() {
                        Ok(job)
                            if job["state"] == "running"
                                && blocks_update(job["kind"].as_str().unwrap_or("")) =>
                        {
                            blockers.push(Blocker::Active {
                                workspace: controller
                                    .dir
                                    .parent()
                                    .and_then(|p| p.file_name())
                                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
                                what: job_label(&language, job["kind"].as_str().unwrap_or("")),
                                elapsed_ms: None,
                            })
                        }
                        Ok(_) => {}
                        Err(error) => blockers.push(Blocker::Unknown {
                            what: "run job".into(),
                            error,
                        }),
                    }
                }
            }
            Err(_) => blockers.push(Blocker::Unknown {
                what: "run job".into(),
                error: crate::ui::messages::text("native.surface_state_poisoned").into(),
            }),
        }
        // Runs of every saved workspace, not only the open one.
        match saved_runs() {
            Ok(runs) => {
                for (name, run) in runs {
                    blockers.extend(run_blocker(&language, &name, &run));
                }
            }
            Err(error) => blockers.push(Blocker::Unknown {
                what: "workspace list".into(),
                error,
            }),
        }
        if blockers.is_empty() {
            None
        } else {
            let jobs: Vec<_> = blockers
                .iter()
                .filter_map(|blocker| match blocker {
                    Blocker::Retained { job, digest, .. } => {
                        Some(serde_json::json!({"job": job, "digest": digest}))
                    }
                    _ => None,
                })
                .collect();
            Some(
                serde_json::json!({"blocked": message(&language, &blockers), "retained_jobs": jobs}),
            )
        }
    }
}

/// Every run folder (with its workspace name) of every saved workspace.
pub(super) fn saved_runs() -> Result<Vec<(String, PathBuf)>, String> {
    let mut runs = Vec::new();
    for workspace in workspaces::saved()? {
        let Ok(entries) = fs::read_dir(&workspace) else {
            continue;
        };
        let name = workspace
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        for run in entries.flatten().map(|e| e.path()) {
            if run.join("report.json").is_file() {
                runs.push((name.clone(), run));
            }
        }
    }
    Ok(runs)
}
