use super::*;

impl Startup {
    pub(super) fn dispatch_operation(
        &self,
        request: Request,
        saved: &mut Saved,
    ) -> Result<serde_json::Value, String> {
        match request {
            Request::WorkspaceBriefing {}
            | Request::McpApplied {}
            | Request::GoalResult { .. }
            | Request::GoalUsage { .. }
            | Request::GoalFolder { .. }
            | Request::DeleteGoal { .. }
            | Request::StopPlanning {}
            | Request::CachePreview {}
            | Request::AgentSessions {}
            | Request::StopSession { .. }
            | Request::CleanSessions { .. }
            | Request::Chat { .. }
            | Request::ChatHistory {}
            | Request::OpenChatLink { .. }
            | Request::ChatReset {}
            | Request::CacheClear { .. } => unreachable!(),
            Request::McpSave { settings, .. } => self.save_mcp(saved, &settings),
            Request::McpDiscover { server, .. } => self.launch_mcp(saved, Some(&server), false),
            Request::McpPreview { retry, .. } => self.launch_mcp(saved, None, retry),
            Request::OptimizeGoal { goal, answers, .. } => {
                self.launch_optimize(saved, goal, answers)
            }
            Request::McpApply {
                preview_id,
                selected,
                ..
            } => self.apply_mcp(saved, &preview_id, &selected),
            Request::SaveAutoMerge { enabled, .. } => {
                let mut next = saved.clone();
                next.config.auto_merge = enabled;
                self.store(&next)?;
                *saved = next;
                Ok(serde_json::json!({"saved":true}))
            }
            Request::Save { config, .. } => {
                let mut config = *config;
                // DD-131: a changed executable drops full access before validation.
                super::super::profiles::derive_permissions(&mut config.profiles);
                validate_profiles(&config.profiles)?;
                // DD-72: an empty workspace has no coordinator yet.
                let empty = config.profiles.is_empty() && config.coordinator.is_empty();
                if !empty && !config.profiles.iter().any(|p| p.id == config.coordinator) {
                    return Err(
                        crate::ui::messages::text("native.coordinator_is_not_registered").into(),
                    );
                }
                validate_name(&config.name)?;
                crate::roles::validate(&config.roles, &config.profiles)?;
                // GitHub #1018: typed `jira:KEY` and dialog `[Jira:KEY]` references are stored one way.
                config.goal = crate::ui::source_references::canonical(&config.goal);
                if config.goal.len() > 16 * 1024 {
                    return Err(crate::ui::messages::text("native.goal_exceeds_16_kib").into());
                }
                if !config.repository.as_os_str().is_empty() {
                    config.repository = project::directory(&config.repository)?;
                    if self.broker.dir.starts_with(&config.repository) {
                        return Err(crate::ui::messages::text(
                            "native.startup_artifacts_must_be_outside_repository",
                        )
                        .into());
                    }
                }
                config.mcp = saved.config.mcp.clone();
                config.goal_sources = saved.config.goal_sources.clone();
                profiles::carry_over(&mut config.profiles, &saved.config.profiles);
                config
                    .profiles
                    .iter_mut()
                    .for_each(profiles::derive_permission);
                // DD-61: slugs are work records, changed only by slug operations.
                config.slugs = saved.config.slugs.clone();
                config.plan_rules = saved.config.plan_rules.clone();
                config.active_slug = saved.config.active_slug.clone();
                config.messenger = saved.config.messenger.clone();
                // DD-58: keep a reviewed plan unless what it was reviewed against changed.
                let same_scope = config.goal == saved.config.goal
                    && config.repository == saved.config.repository
                    && serde_json::to_value(config.workspace_mode).ok()
                        == serde_json::to_value(saved.config.workspace_mode).ok();
                let same_agents = profiles::execution_view(&config.profiles)?
                    == profiles::execution_view(&saved.config.profiles)?;
                // GitHub #564: changed agents or roles re-assign the ready plan instead of discarding it.
                let followed = same_scope
                    && (!same_agents || config.roles != saved.config.roles)
                    && saved.proposal.as_ref().is_some_and(|p| {
                        p.phase == "ready"
                            && super::super::assignments::follow_roles(p, &config).is_ok()
                    });
                let keep = followed || (same_scope && same_agents);
                let next = Saved {
                    imports: if config.goal == saved.config.goal {
                        saved.imports.clone()
                    } else {
                        None
                    },
                    mcp_result: if config.goal == saved.config.goal {
                        saved.mcp_result.clone()
                    } else {
                        None
                    },
                    mcp_catalogs: saved.mcp_catalogs.clone(),
                    chat_result: saved.chat_result.clone(),
                    optimize_result: saved.optimize_result.clone(),
                    config,
                    proposal: if keep { saved.proposal.clone() } else { None },
                    job: if keep { saved.job.clone() } else { None },
                    quota_job: saved.quota_job.clone(),
                    chat_job: saved.chat_job.clone(),
                    metadata_queue: saved.metadata_queue.clone(),
                    metadata_input: saved.metadata_input.clone(),
                    metadata_settled: saved.metadata_settled.clone(),
                    metadata_error: saved.metadata_error.clone(),
                    last_run: saved.last_run.clone(),
                };
                self.store(&next)?;
                *saved = next;
                Ok(serde_json::json!({"saved":true}))
            }
            Request::Catalog {
                agent,
                mut catalog,
                probe_timeout_seconds,
                ..
            } => {
                validate_catalog(&catalog)?;
                catalog.origin = crate::plan::CatalogOrigin::Manual;
                let mut next = saved.clone();
                let profile = next
                    .config
                    .profiles
                    .iter_mut()
                    .find(|p| p.id == agent)
                    .ok_or(crate::ui::messages::text("native.unknown_agent"))?;
                // GitHub #1340: probe results come only from a probe run; kept IDs keep theirs.
                catalog.checks = profile
                    .catalog
                    .as_ref()
                    .map(|old| old.checks.clone())
                    .unwrap_or_default();
                catalog
                    .checks
                    .retain(|model, _| catalog.models.contains(model));
                if let Some(seconds) = probe_timeout_seconds {
                    crate::models::validate_probe_timeout(seconds)?;
                    profile.model_probe_timeout_seconds = Some(seconds);
                }
                profile.catalog = Some(catalog);
                // DD-57: observed models are metadata; a reviewed plan stays valid.
                next.job = None;
                self.store(&next)?;
                *saved = next;
                Ok(serde_json::json!({"saved":true}))
            }
            Request::Quota { .. } => unreachable!("quota handled separately"),
            Request::Discover { .. } => unreachable!("metadata handled separately"),
            Request::Prepare { slug, .. } => self.start_planning(saved, None, slug),
            Request::ReadPlan { path, slug, .. } => self.start_planning(saved, Some(&path), slug),
            Request::NextPhase { .. } => self.next_phase(saved),
            Request::SavePlanRules { scope, text, .. } => self.save_plan_rules(saved, &scope, text),
            Request::CommitBaseline { .. } => self.commit_baseline(saved),
            Request::IgnoreOsFiles { .. } => self.ignore_os_files(saved),
            Request::NewGoal { .. } => self.change_goal(saved, None),
            Request::SelectGoal { slug, .. } => self.change_goal(saved, Some(slug)),
            Request::CreateSlug { slug, .. } => self.create_slug(saved, slug),
            Request::SaveProfiles {
                profiles, renames, ..
            } => self.save_profiles(saved, profiles, &renames),
            Request::ExportSettings { folder, .. } => self.export_settings(saved, &folder),
            Request::SaveMessenger {
                settings,
                url,
                token,
                relay_url,
                relay_secret,
                ..
            } => self.save_messenger(saved, settings, [url, token, relay_url, relay_secret]),
            Request::ImportSettings {
                folder,
                keep_verified,
                ..
            } => self.import_settings(saved, &folder, keep_verified),
            // DD-45: a hand-written plan starts from an empty form; no coordinator or job.
            Request::Draft { .. } => self.draft_plan(saved),
            Request::Edit {
                tasks,
                workspace_mode,
                digest,
                ..
            } => self.edit_plan(saved, tasks, workspace_mode, digest),
            Request::Start { digest, revision } => self.start_plan(saved, digest, revision),
            Request::Snapshot { .. }
            | Request::BaselineStatus {}
            | Request::Messenger {}
            | Request::TestMessenger { .. }
            | Request::PreviewSettings { .. } => unreachable!(),
        }
    }
}
