use super::*;

impl Startup {
    /// #943: subsequent Phases are re-planned from completed outcomes.
    pub(super) fn next_phase(&self, saved: &mut Saved) -> Result<serde_json::Value, String> {
        if let Some(block) = self.retained_phase_block() {
            let error = block["blocked"].as_str().unwrap_or_default().to_owned();
            if let Some(run) = self.last_run(saved) {
                self.set_phase_block(Some((run, block)));
            }
            return Err(error);
        }
        let prepared = self.prepare_next_phase(saved)?;
        self.apply_next_phase(saved, prepared)
    }

    pub(super) fn prepare_next_phase(&self, saved: &Saved) -> Result<NextPhase, String> {
        let slug = saved
            .config
            .active_slug
            .clone()
            .ok_or(crate::ui::messages::text("native.no_active_slug"))?;
        let root = crate::slugs::root(
            &saved.config.repository,
            &self.broker.dir,
            &saved.config.name,
            &slug,
        );
        let phase = crate::slug_progress::progress(&root)["current_phase"]
            .as_str()
            .map(str::to_owned)
            .ok_or(crate::ui::messages::text(
                "native.every_phase_of_this_slug_is_completed",
            ))?;
        let base = Plan {
            goal: saved.config.goal.clone(),
            agents: saved.config.profiles.clone(),
            tasks: vec![],
            workspace_mode: saved.config.workspace_mode,
        };
        let plan = crate::phases::run_plan(&root, &phase, &base)?;
        let step = if self.phase_requires_replan(&root, &phase)? {
            let rules = crate::plan_rules::for_repository(
                saved.config.plan_rules.as_deref(),
                &saved.config.repository,
            )?;
            PhaseStep::Replan { root, rules }
        } else {
            let repo = self.execution_repository(saved)?;
            repo.clean()?;
            let head = repo.head()?;
            PhaseStep::Review {
                workspace: repo.root,
                head,
            }
        };
        Ok(NextPhase {
            slug,
            phase,
            plan,
            step,
        })
    }

    pub(super) fn apply_next_phase(
        &self,
        saved: &mut Saved,
        prepared: NextPhase,
    ) -> Result<serde_json::Value, String> {
        let NextPhase {
            slug,
            phase,
            plan,
            step,
        } = prepared;
        let (workspace, head) = match step {
            PhaseStep::Replan { root, rules } => {
                return self.launch_phase_replan(saved, &root, &phase, plan, rules);
            }
            PhaseStep::Review { workspace, head } => (workspace, head),
        };
        let directory = self
            .broker
            .dir
            .join(format!("plan-{}", crate::native_guard::session_id()?));
        fs::create_dir(&directory).map_err(|e| e.to_string())?;
        write(&directory.join("plan.json"), &plan)?;
        write(&directory.join("review.json"), &plan)?;
        let mut next = saved.clone();
        next.proposal = Some(Proposal {
            workspace: Some(workspace),
            directory,
            repository_base: head,
            run: self
                .broker
                .dir
                .join(format!("run-{}", crate::native_guard::session_id()?)),
            phase: "ready".into(),
            slug: Some(slug),
            slug_phase: Some(phase.clone()),
        });
        next.job = None;
        self.store(&next)?;
        *saved = next;
        Ok(serde_json::json!({"phase":phase}))
    }
}

pub(super) struct NextPhase {
    slug: String,
    pub(super) phase: String,
    plan: Plan,
    step: PhaseStep,
}

enum PhaseStep {
    Replan { root: PathBuf, rules: String },
    Review { workspace: PathBuf, head: String },
}
