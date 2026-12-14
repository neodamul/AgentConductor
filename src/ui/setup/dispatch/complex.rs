use super::*;

impl Startup {
    pub(super) fn draft_plan(&self, saved: &mut Saved) -> Result<serde_json::Value, String> {
        let config = &saved.config;
        if config.goal.trim().is_empty() {
            return Err(crate::ui::messages::text("native.enter_a_nonempty_goal").into());
        }
        validate_profiles(&config.profiles)?;
        let agent = &config
            .profiles
            .first()
            .ok_or(crate::ui::messages::text(
                "native.register_an_agent_before_writing_a_plan",
            ))?
            .id;
        self.source_context(saved)?;
        let repo = self.execution_repository(saved)?;
        repo.clean()?;
        if self.broker.dir.starts_with(&repo.root) {
            return Err(crate::ui::messages::text(
                "native.startup_artifacts_must_be_outside_repository",
            )
            .into());
        }
        let tasks = ["development", "testing", "documentation"]
            .iter()
            .enumerate()
            .map(|(i, role)| {
                let ruled = config.roles.get(*role).and_then(|agents| agents.first());
                Task {
                    test_expect_failure: false,
                    id: format!("task-{}", i + 1),
                    agent: ruled.map_or(agent, |rule| &rule.agent).clone(),
                    prompt: String::new(),
                    paths: vec![],
                    depends_on: vec![],
                    test_command: vec![],
                    model: ruled.and_then(|rule| rule.model.clone()),
                    role: ruled.map(|_| (*role).to_string()),
                    // GitHub #1066: a drafted task starts with its role's Effort.
                    execution_options: ruled
                        .and_then(|rule| rule.effort.clone())
                        .map(|effort| [("effort".to_string(), effort)].into())
                        .unwrap_or_default(),
                    task_type: None,
                    fallback: None,
                }
            })
            .collect();
        let plan = Plan {
            goal: config.goal.clone(),
            agents: config.profiles.clone(),
            tasks,
            workspace_mode: config.workspace_mode,
        };
        let directory = self
            .broker
            .dir
            .join(format!("plan-{}", crate::native_guard::session_id()?));
        fs::create_dir(&directory).map_err(|e| e.to_string())?;
        write(&directory.join("review.json"), &plan)?;
        saved.proposal = Some(Proposal {
            workspace: Some(repo.root.clone()),
            directory,
            repository_base: repo.head()?,
            run: self
                .broker
                .dir
                .join(format!("run-{}", crate::native_guard::session_id()?)),
            phase: "ready".into(),
            slug: None,
            slug_phase: None,
        });
        saved.job = None;
        self.store(saved)?;
        Ok(serde_json::json!({"drafted":true}))
    }

    pub(super) fn edit_plan(
        &self,
        saved: &mut Saved,
        tasks: Vec<Task>,
        workspace_mode: crate::plan::WorkspaceMode,
        digest: Option<String>,
    ) -> Result<serde_json::Value, String> {
        let proposal = saved
            .proposal
            .as_ref()
            .ok_or(crate::ui::messages::text("native.no_generated_plan"))?;
        if proposal.phase != "ready" {
            return Err(crate::ui::messages::text("native.plan_is_not_ready_for_review").into());
        }
        if let Some(expected) = digest {
            let current: Plan = read(&proposal.directory.join("review.json"))?;
            let actual =
                workflow::digest(&serde_json::to_vec(&current).map_err(|e| e.to_string())?);
            if expected != actual {
                return Err("the reviewed plan changed; refresh before saving edits".into());
            }
        }
        let plan = Plan {
            goal: saved.config.goal.clone(),
            agents: saved.config.profiles.clone(),
            tasks,
            workspace_mode,
        };
        plan.validate()?;
        write(&proposal.directory.join("review.json"), &plan)?;
        saved.config.workspace_mode = workspace_mode;
        self.store(saved)?;
        Ok(serde_json::json!({"saved":true}))
    }

    pub(super) fn start_plan(
        &self,
        saved: &mut Saved,
        digest: String,
        revision: String,
    ) -> Result<serde_json::Value, String> {
        self.start_plan_as(saved, digest, revision, false)
    }
    pub(in crate::ui::setup) fn start_plan_as(
        &self,
        saved: &mut Saved,
        digest: String,
        revision: String,
        automatic: bool,
    ) -> Result<serde_json::Value, String> {
        let proposal = saved
            .proposal
            .as_ref()
            .ok_or(crate::ui::messages::text("native.no_generated_plan"))?;
        if proposal.phase != "ready" {
            return Err(crate::ui::messages::text(
                "native.plan_is_not_ready_for_execution_consent",
            )
            .into());
        }
        let path = proposal.directory.join("review.json");
        let plan: Plan = read(&path)?;
        plan.validate()?;
        if let Some(path) = plan.tasks.iter().flat_map(|task| &task.paths).find(|path| {
            !saved.config.repository.as_os_str().is_empty()
                && path.split('/').next().is_some_and(|first| {
                    saved
                        .config
                        .slugs
                        .iter()
                        .any(|slug| first.eq_ignore_ascii_case(&slug.slug))
                })
        }) {
            return Err(crate::ui::messages::render(
                "native.task_scope_is_inside_a_goal_folder",
                &[("path", &path.to_string())],
            ));
        }
        if plan.goal != saved.config.goal
            || profiles::execution_view(&plan.agents)?
                != profiles::execution_view(&saved.config.profiles)?
        {
            return Err(crate::ui::messages::text(
                "native.reviewed_plan_changed_the_registered_profiles_or_goal",
            )
            .into());
        }
        if workflow::digest(&serde_json::to_vec(&plan).map_err(|e| e.to_string())?) != digest {
            return Err(
                crate::ui::messages::text("native.approve_the_exact_reviewed_plan_digest").into(),
            );
        }
        self.source_context(saved)?;
        workflow::validate_permissions(&plan)?;
        // Automatic continuation is admitted here; repository scans stay in startup-run.
        let repository = if automatic {
            saved.config.repository.clone()
        } else {
            let repo = Repository::open(
                proposal
                    .workspace
                    .as_deref()
                    .unwrap_or(&saved.config.repository),
            )?;
            if let Some(source) = crate::folder::load(&repo.root)? {
                source.validate()?;
            }
            repo.clean()?;
            if repo.head()? != proposal.repository_base {
                return Err(crate::ui::messages::text(
                    "native.repository_changed_since_planning_generate_a_new_plan",
                )
                .into());
            }
            crate::folder::activate(&repo, &saved.config.repository)?.root
        };
        crate::state::Store::open(self.broker.dir.join("state.sqlite"))?.record(
            if automatic {"automatic_phase_consent"} else {"plan_execution_consent"},
            &serde_json::json!({"digest":digest,"revision":revision,"repository_base":proposal.repository_base,"plan":path}),
            if automatic {"Unchanged Phase continued under the original reviewed plan"} else {crate::ui::messages::text("native.human_approved_the_exact_reviewed_startup_plan")},
        )?;
        let run = if proposal.run.exists() {
            self.broker
                .dir
                .join(format!("run-{}", crate::native_guard::session_id()?))
        } else {
            proposal.run.clone()
        };
        let fallback = proposal.directory.join("coordinator-fallback.json");
        if fallback.is_file() {
            let switch: crate::coordinator::fallback::Switch = read(&fallback)?;
            write(&run.with_extension("coordinator-planning.json"), &switch)?;
        }
        workflow::set_auto_resume(&run, saved.config.auto_resume)?;
        workflow::set_auto_merge(&run, saved.config.auto_merge, &plan)?;
        let mut args = vec![
            "startup-run".into(),
            path.to_string_lossy().into(),
            repository.to_string_lossy().into(),
            run.to_string_lossy().into(),
            digest,
            proposal.repository_base.clone(),
        ];
        if let (Some(slug), Some(phase)) = (&proposal.slug, &proposal.slug_phase) {
            let root = crate::slugs::root(
                &saved.config.repository,
                &self.broker.dir,
                &saved.config.name,
                slug,
            );
            if automatic {
                let progress = crate::slug_progress::progress(&root);
                let phases = progress["phases"].as_array().ok_or("missing phases")?;
                let number = phases
                    .iter()
                    .position(|p| p["id"] == *phase)
                    .ok_or("unknown Phase")?
                    + 1;
                write(
                    &run.with_extension("phase-continuation.json"),
                    &serde_json::json!({"number":number,"total":phases.len(),"previous":number-1,"unchanged":true}),
                )?;
            }
            workflow::link_phase_at_launch(&run, &root, phase)?;
            args.extend([
                "--phase".into(),
                root.to_string_lossy().into(),
                phase.clone(),
            ]);
        }
        if saved.config.messenger.enabled {
            crate::messenger::link_run(
                &run,
                &self.broker.dir,
                &saved.config.name,
                &saved.config.goal,
                &saved.config.messenger,
            )?;
        }
        if let Some(coordinator) = saved
            .config
            .profiles
            .iter()
            .find(|profile| profile.id == saved.config.coordinator)
        {
            std::fs::write(
                crate::native_guard::orchestrator_path(&run),
                serde_json::to_vec_pretty(coordinator).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        }
        if !automatic {
            let _ = fs::remove_file(self.broker.dir.join("phase-chain.stop"));
        }
        let mut next = saved.clone();
        let proposal = next.proposal.as_mut().unwrap();
        proposal.phase = "starting".into();
        proposal.run = run.clone();
        next.last_run = Some(run.clone());
        let result = self.launch(&mut next, "start", args);
        // A persistence error after spawn must still leave the in-memory job owned.
        if result.is_ok() || next.job.as_ref().map(|j| &j.id) != saved.job.as_ref().map(|j| &j.id) {
            *saved = next;
        }
        let mut result = result?;
        result["run"] = serde_json::json!(run);
        Ok(result)
    }
}
