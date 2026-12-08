//! Keep native request routing separate from window/surface lifetime.
use super::*;
mod navigation;
mod run;
use navigation::Navigation;
impl Room {
    pub fn dispatch(&self, bytes: &[u8]) -> Result<serde_json::Value, String> {
        let kind = diagnostics::kind(bytes);
        if kind == "client_timeout" {
            if let Ok(report) = serde_json::from_slice(bytes) {
                diagnostics::client_timeout(&report);
            }
            return Ok(serde_json::json!({}));
        }
        diagnostics::start(&kind, bytes.len());
        let started = std::time::Instant::now();
        let result = self.route(bytes);
        diagnostics::done(&kind, started.elapsed(), result.as_ref().err());
        result.map_err(|error| {
            if crate::failure_policy::lease_contention(&error) {
                crate::ui::messages::text("native.repository_action_finishing").into()
            } else {
                error
            }
        })
    }
    fn route(&self, bytes: &[u8]) -> Result<serde_json::Value, String> {
        if bytes.len() > 64 * 1024 {
            return Err(crate::ui::messages::text("native.native_request_exceeds_64_kib").into());
        }
        let kind: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if kind["kind"] == "render_markdown" {
            let texts: Vec<String> =
                serde_json::from_value(kind["texts"].clone()).map_err(|e| e.to_string())?;
            if !(1..=16).contains(&texts.len()) {
                return Err("Markdown batches must contain 1..16 text values".into());
            }
            return Ok(serde_json::json!({
                "html": texts.iter().map(|text| crate::manual::render_chat(text)).collect::<Vec<_>>()
            }));
        }
        if kind["kind"] == "open_chat_link" {
            return super::open_content_link(kind["url"].as_str().unwrap_or_default());
        }
        if kind["kind"] == "mcp_source_suggestions" {
            let goal = kind["goal"]
                .as_str()
                .ok_or("source suggestion request requires a goal")?;
            return Ok(serde_json::json!({
                "references": source_references::references(goal),
                "reference_ranges": source_references::reference_ranges(goal).into_iter().map(|(reference, start, end)| {
                    serde_json::json!({"reference": reference, "start": start, "end": end})
                }).collect::<Vec<_>>(),
                "suggestions": source_references::suggestions(goal)
            }));
        }
        // User request 2026-10-14: the workspace page and the Agent Room stay open side by side.
        // Agent Room requests carry "room": true and go to the run; all others to the workspace.
        let from_room = kind["room"] == true;
        let unwrapped;
        let bytes = if from_room {
            let mut packet = kind.clone();
            if let Some(fields) = packet.as_object_mut() {
                fields.remove("room");
            }
            unwrapped = serde_json::to_vec(&packet).map_err(|e| e.to_string())?;
            unwrapped.as_slice()
        } else {
            bytes
        };
        if kind["kind"] == "manual_document" {
            let html = match kind["language"].as_str() {
                Some("en") => include_str!("../../docs/user-manual.html"),
                Some("ko") => include_str!("../../docs/user-manual.ko.html"),
                _ => return Err("unsupported manual language".into()),
            };
            return Ok(serde_json::json!({"html":html}));
        }
        // #468: the About screen's once-per-version state is an app preference, independent of any workspace.
        match kind["kind"].as_str() {
            Some("about_status") => return Ok(about::status()),
            Some("about_seen") => return about::seen(),
            _ => {}
        }
        if kind["kind"] == "close_window" {
            return self.close_window(kind["stop"] == true);
        }
        // A completed Room asks the Workspace surface for the Goal-wide history across Phase runs.
        if from_room && kind["kind"] == "goal_result" {
            return self
                .surface()?
                .ok_or(crate::ui::messages::text(
                    "native.startup_surface_unavailable",
                ))?
                .dispatch(bytes);
        }
        if matches!(
            kind["kind"].as_str(),
            Some("report_bug" | "bug_report_files" | "release_notes")
        ) {
            return crate::bug_report::handle(kind);
        }
        if kind["kind"] == "discard_update_job" {
            let startup = self.surface()?.ok_or_else(|| {
                crate::ui::messages::text("native.startup_surface_unavailable").to_string()
            })?;
            startup.discard_update_job(
                kind["job"].as_str().unwrap_or_default(),
                kind["digest"].as_str().unwrap_or_default(),
            )?;
            startup.recheck_phase_block();
            startup.request_advance();
            return Ok(self
                .update_blocked()
                .unwrap_or_else(|| serde_json::json!({})));
        }
        // DD-135: update checks and installs work from any surface.
        if let Some(update @ ("update_status" | "check_update" | "apply_update")) =
            kind["kind"].as_str()
        {
            return self.update(update);
        }
        // #130: where updates come from and are downloaded to.
        if matches!(
            kind["kind"].as_str(),
            Some("update_settings" | "set_update_settings")
        ) {
            return Self::update_source(&kind);
        }
        if matches!(
            kind["kind"].as_str(),
            Some(
                "open_run"
                    | "home"
                    | "pick_folder"
                    | "pick_file"
                    | "pick_executable"
                    | "resolve_executable"
                    | "workspaces"
                    | "switch_workspace"
                    | "create_workspace"
                    | "forget_workspace"
                    | "delete_workspace"
                    | "saved_workspaces"
                    | "open_workspace"
                    | "set_language"
                    | "set_theme"
                    | "signal_transport"
                    | "set_signal_transport"
            )
        ) {
            let _navigation = if matches!(
                kind["kind"].as_str(),
                Some(
                    "switch_workspace" | "create_workspace" | "open_workspace" | "delete_workspace"
                )
            ) {
                Some(
                    self.workspace_navigation
                        .lock()
                        .map_err(|_| crate::ui::messages::text("native.surface_state_poisoned"))?,
                )
            } else {
                None
            };
            let startup = self.surface()?.ok_or(crate::ui::messages::text(
                "native.startup_surface_unavailable",
            ))?;
            match serde_json::from_slice::<Navigation>(bytes).map_err(|e| e.to_string())? {
                Navigation::PickFolder {} => {
                    return Ok(serde_json::json!({"path":picker::pick_folder()?}));
                }
                Navigation::PickFile {} => {
                    return Ok(serde_json::json!({"path":picker::pick_file()?}));
                }
                Navigation::PickExecutable {} => {
                    return Ok(serde_json::json!({"path":picker::pick_executable()?}));
                }
                Navigation::ResolveExecutable { executable } => {
                    return Ok(serde_json::json!({"path":crate::executable::resolve(&executable)}));
                }
                Navigation::Workspaces {} => return self.workspaces(),
                Navigation::SwitchWorkspace { path } => {
                    return self.switch_workspace(&path);
                }
                Navigation::CreateWorkspace { name } => {
                    return self.create_workspace(&name);
                }
                Navigation::ForgetWorkspace { path } => return self.forget_workspace(&path),
                Navigation::DeleteWorkspace {
                    path,
                    name,
                    replacement,
                } => {
                    drop(startup);
                    return self.delete_workspace(&path, &name, replacement.as_deref());
                }
                Navigation::SavedWorkspaces {} => return self.saved_workspaces(),
                Navigation::OpenWorkspace { path } => {
                    return self.open_workspace(&path);
                }
                Navigation::SetLanguage { language } => {
                    language::save(&language)?;
                    return Ok(serde_json::json!({"language":language}));
                }
                Navigation::SetTheme { theme } => {
                    language::save_theme(&theme)?;
                    return Ok(serde_json::json!({"theme":theme}));
                }
                // DD-100: workspace signal preference and the last effective route.
                Navigation::SignalTransport {} => {
                    use crate::cooperative::route;
                    return Ok(serde_json::json!({
                        "preference": route::load_preference(startup.root()),
                        "last": route::last(startup.root()),
                    }));
                }
                Navigation::SetSignalTransport { preference } => {
                    crate::cooperative::route::save_preference(startup.root(), &preference)?;
                    return Ok(serde_json::json!({"preference":preference}));
                }
                Navigation::OpenRun {} => {
                    let mut controller = self
                        .controller
                        .lock()
                        .map_err(|_| crate::ui::messages::text("native.surface_state_poisoned"))?;
                    // A room kept open for an earlier run is replaced by the workspace's current one.
                    let active = startup.active_run()?;
                    let stale = controller
                        .as_ref()
                        .is_some_and(|open| active.as_ref().is_some_and(|run| *run != open.dir));
                    if controller.is_none() || stale {
                        let dir = active
                            .ok_or(crate::ui::messages::text("native.run_is_not_ready_to_open"))?;
                        *self.run_lease.lock().map_err(|_| {
                            crate::ui::messages::text("native.window_lease_state_poisoned")
                        })? = None;
                        let lease = crate::leases::Lease::acquire(&dir.join("ui-window.lock"))?;
                        let next = Arc::new(Controller {
                            dir,
                            exe: startup.executable().to_owned(),
                            job: Mutex::new(None),
                        });
                        next.automatic(startup.auto_resume())?;
                        *controller = Some(next);
                        *self.run_lease.lock().map_err(|_| {
                            crate::ui::messages::text("native.window_lease_state_poisoned")
                        })? = Some(lease);
                    }
                }
                // Returning to the workspace keeps the Agent Room open, so its progress stays
                // live and switching back is instant (user request 2026-10-14).
                Navigation::Home {} => {}
            }
            let run = self
                .controller
                .lock()
                .map_err(|_| crate::ui::messages::text("native.surface_state_poisoned"))?
                .as_ref()
                .map(|open| open.dir.clone());
            return Ok(serde_json::json!({"opened":true,"run":run}));
        }
        if !from_room {
            let changing_goal = matches!(kind["kind"].as_str(), Some("new_goal" | "select_goal"));
            let deleting_goal = kind["kind"] == "delete_goal";
            let _goal_navigation = if changing_goal || deleting_goal {
                Some(
                    self.workspace_navigation
                        .lock()
                        .map_err(|_| messages::text("native.surface_state_poisoned"))?,
                )
            } else {
                None
            };
            if let Some(surface) = self.surface()? {
                // GitHub #691: the room's controller lock is released before the (possibly slow) job poll.
                let open_run = self
                    .controller
                    .lock()
                    .map_err(|_| messages::text("native.surface_state_poisoned"))?
                    .clone();
                if changing_goal && open_run.is_some_and(|run| run.busy()) {
                    return Err(
                        messages::text("native.finish_or_stop_run_before_changing_goals").into(),
                    );
                }
                let result = surface.dispatch(bytes);
                if (changing_goal || deleting_goal)
                    && result.as_ref().is_ok_and(|value| value["changed"] == true)
                {
                    *self
                        .controller
                        .lock()
                        .map_err(|_| messages::text("native.surface_state_poisoned"))? = None;
                    *self
                        .run_lease
                        .lock()
                        .map_err(|_| messages::text("native.window_lease_state_poisoned"))? = None;
                }
                return result;
            }
        }
        self.dispatch_run(bytes)
    }
}
