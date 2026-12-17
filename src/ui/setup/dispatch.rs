use super::*;

mod complex;
mod operation;
mod readonly;

impl Startup {
    pub fn dispatch(&self, bytes: &[u8]) -> Result<serde_json::Value, String> {
        if bytes.len() > 64 * 1024 {
            return Err(crate::ui::messages::text("native.native_request_exceeds_64_kib").into());
        }
        let request: Request = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if let Request::OpenChatLink { url } = &request {
            return super::super::open_content_link(url);
        }
        self.request_advance();
        let waiting = std::time::Instant::now();
        let mut saved = self
            .saved
            .lock()
            .map_err(|_| crate::ui::messages::text("native.startup_settings_poisoned"))?;
        crate::ui::diagnostics::step("lock", waiting.elapsed());
        self.guard_completed_request(&saved, &request)?;
        if matches!(request, Request::WorkspaceBriefing {}) {
            let view = saved.clone();
            drop(saved);
            return self.workspace_briefing(&view);
        }
        if matches!(request, Request::McpApplied {}) {
            let view = saved.clone();
            drop(saved);
            return self.applied_mcp(&view);
        }
        if let Request::GoalResult { slug }
        | Request::GoalUsage { slug }
        | Request::GoalFolder { slug, .. } = &request
        {
            let view = saved.clone();
            drop(saved);
            return match &request {
                Request::GoalResult { .. } => self.goal_result(&view, slug),
                Request::GoalUsage { .. } => self.goal_usage(&view, slug),
                Request::GoalFolder { open, .. } => self.goal_folder(&view, slug, *open),
                _ => unreachable!(),
            };
        }
        // Folder removal may be slow. Keep snapshots available, and reject competing
        // mutations rather than making their native request threads wait for deletion.
        let deletion = self.goal_deletion.try_lock();
        if deletion.is_err() {
            if let Request::Snapshot {
                icons,
                mcp_result,
                quota_refresh_last,
            } = request
            {
                let view = saved.clone();
                drop(saved);
                let job = self.job(&view)?;
                return self.snapshot_state(
                    &view,
                    &job,
                    &serde_json::Value::Null,
                    icons,
                    mcp_result,
                    &quota_refresh_last,
                );
            }
            return Err("Goal deletion is in progress; retry after it finishes".into());
        }
        if !matches!(request, Request::DeleteGoal { .. }) {
            drop(deletion);
        }
        if let Request::Chat { revision, text } = &request {
            return self.dispatch_chat(&mut saved, revision, text);
        }
        if matches!(request, Request::StopPlanning {}) {
            return self.stop_planning(&mut saved);
        }
        if matches!(request, Request::AgentSessions {}) {
            return self.agent_sessions();
        }
        if let Request::StopSession { run } = &request {
            return self.stop_session(run);
        }
        if let Request::CleanSessions { sessions } = &request {
            return self.clean_sessions(sessions);
        }
        if matches!(request, Request::CachePreview {}) {
            return self.cache_preview(&saved);
        }
        if let Request::CacheClear { digest } = &request {
            return self.clear_cache(&saved, Some(digest), 0);
        }
        if let Request::Snapshot {
            icons,
            mcp_result,
            quota_refresh_last,
        } = request
        {
            // Build the snapshot from a copy. Advancing startup state uses a separate worker.
            let view = saved.clone();
            drop(saved);
            let job = self.present_job(&view, self.job(&view)?);
            let metadata_job = self.present_metadata(&view)?;
            let building = std::time::Instant::now();
            let answer = self.snapshot_state(
                &view,
                &job,
                &metadata_job,
                icons,
                mcp_result,
                &quota_refresh_last,
            );
            crate::ui::diagnostics::step("snapshot", building.elapsed());
            return answer;
        }
        if let Request::BaselineStatus {} = request {
            return self.baseline_status(&saved);
        }
        if let Request::PreviewSettings { folder } = &request {
            return self.preview_settings(&saved, folder);
        }
        if let Request::ChatHistory {} = request {
            return Ok(self.chat_history(&saved));
        }
        if let Request::ChatReset {} = request {
            return self.chat_reset(&mut saved);
        }
        if let Request::Messenger {} = request {
            let mut status = crate::messenger::status(&self.broker.dir, &saved.config.messenger);
            status["revision"] = self.revision(&saved)?.into();
            return Ok(status);
        }
        if let Request::TestMessenger { settings, url } = &request {
            let name = saved.config.name.clone();
            drop(saved);
            crate::messenger::test(&self.broker.dir, settings, url.as_deref(), &name)?;
            return Ok(serde_json::json!({"sent":true}));
        }
        if let Request::Quota { agent, revision }
        | Request::Discover {
            agent, revision, ..
        } = &request
        {
            if revision != &self.revision(&saved)? {
                return Err(crate::ui::messages::text(
                    "native.startup_state_changed_since_review_refresh_before_acting",
                )
                .into());
            }
            let kind = if matches!(request, Request::Quota { .. }) {
                "quota"
            } else {
                "catalog"
            };
            let recheck = matches!(request, Request::Discover { recheck: true, .. });
            return self.enqueue_metadata(&mut saved, kind, agent, recheck);
        }
        if let Request::DeleteGoal {
            revision,
            slug,
            goal,
            root,
        } = &request
        {
            if revision != &self.revision(&saved)? {
                return Err(messages::text(
                    "native.startup_state_changed_since_review_refresh_before_acting",
                )
                .into());
            }
            let mut view = saved.clone();
            drop(saved);
            return self.delete_goal(&mut view, slug, goal, root);
        }
        // A run has its own notification settings, but reads credentials from the
        // workspace. Only a save that keeps all credentials can skip the job gate.
        if !matches!(
            request,
            Request::SaveMessenger {
                url: None,
                token: None,
                relay_url: None,
                relay_secret: None,
                ..
            }
        ) {
            if self.job(&saved)?["state"] == "running" {
                let key = if matches!(request, Request::SaveMessenger { .. }) {
                    "native.messenger_credentials_wait_for_job"
                } else {
                    "native.startup_operation_still_running"
                };
                return Err(crate::ui::messages::text(key).into());
            }
            self.ensure_no_live_jobs()?;
        }
        if matches!(
            request,
            Request::NewGoal { .. }
                | Request::Prepare { .. }
                | Request::Draft { .. }
                | Request::ReadPlan { .. }
                | Request::NextPhase { .. }
                | Request::Start { .. }
        ) {
            crate::ui::workspaces::project::validate_owner(
                &saved.config.repository,
                &self.broker.dir,
            )?;
        }
        let revision = match &request {
            Request::McpSave { revision, .. }
            | Request::McpDiscover { revision, .. }
            | Request::McpPreview { revision, .. }
            | Request::Chat { revision, .. }
            | Request::OptimizeGoal { revision, .. }
            | Request::McpApply { revision, .. }
            | Request::Save { revision, .. }
            | Request::SaveAutoMerge { revision, .. }
            | Request::Quota { revision, .. }
            | Request::Discover { revision, .. }
            | Request::Catalog { revision, .. }
            | Request::Prepare { revision, .. }
            | Request::NextPhase { revision }
            | Request::SavePlanRules { revision, .. }
            | Request::Draft { revision }
            | Request::ReadPlan { revision, .. }
            | Request::CommitBaseline { revision }
            | Request::IgnoreOsFiles { revision }
            | Request::NewGoal { revision }
            | Request::SelectGoal { revision, .. }
            | Request::CreateSlug { revision, .. }
            | Request::SaveProfiles { revision, .. }
            | Request::ExportSettings { revision, .. }
            | Request::ImportSettings { revision, .. }
            | Request::Edit { revision, .. }
            | Request::Start { revision, .. }
            | Request::SaveMessenger { revision, .. } => revision,
            Request::WorkspaceBriefing {}
            | Request::McpApplied {}
            | Request::GoalResult { .. }
            | Request::GoalUsage { .. }
            | Request::GoalFolder { .. }
            | Request::DeleteGoal { .. }
            | Request::CachePreview {}
            | Request::AgentSessions {}
            | Request::StopSession { .. }
            | Request::CleanSessions { .. }
            | Request::ChatHistory {}
            | Request::OpenChatLink { .. }
            | Request::ChatReset {}
            | Request::CacheClear { .. }
            | Request::StopPlanning {}
            | Request::Snapshot { .. }
            | Request::BaselineStatus {}
            | Request::Messenger {}
            | Request::TestMessenger { .. }
            | Request::PreviewSettings { .. } => {
                unreachable!()
            }
        };
        if revision != &self.revision(&saved)? {
            return Err(crate::ui::messages::text(
                "native.startup_state_changed_since_review_refresh_before_acting",
            )
            .into());
        }
        if matches!(
            request,
            Request::Prepare { .. }
                | Request::Draft { .. }
                | Request::ReadPlan { .. }
                | Request::NextPhase { .. }
                | Request::Start { .. }
        ) {
            let report = self
                .last_run(&saved)
                .and_then(|run| workflow::load(&run).ok());
            if self.repository_busy(&saved, report.as_ref())? {
                return Err(messages::text("native.repository_action_finishing").into());
            }
        }
        self.dispatch_operation(request, &mut saved)
    }
}
