use super::*;
use crate::plan::{AgentProfile, Plan};

pub(super) enum Settlement {
    Plan {
        plan: Plan,
        proposal: Box<Proposal>,
        slug_exclude: Option<PathBuf>,
    },
    Catalog(Vec<AgentProfile>),
}

impl Startup {
    pub(super) fn settle_failed_plan(
        &self,
        saved: &mut Saved,
        job: &serde_json::Value,
    ) -> Result<(), String> {
        let Some(phase @ ("failed" | "interrupted")) = job["state"].as_str() else {
            return Ok(());
        };
        if job["kind"] == "plan"
            && saved
                .job
                .as_ref()
                .is_some_and(|stored| job["id"] == stored.id.as_str())
            && saved
                .proposal
                .as_ref()
                .is_some_and(|proposal| proposal.phase == "planning")
        {
            let mut next = saved.clone();
            if let Some(proposal) = &mut next.proposal {
                proposal.phase = phase.into();
            }
            self.store(&next)?;
            *saved = next;
        }
        Ok(())
    }

    pub(super) fn settle_failed_start(
        &self,
        saved: &mut Saved,
        job: &serde_json::Value,
    ) -> Result<(), String> {
        let Some(proposal) = saved.proposal.as_ref().filter(|p| p.phase == "starting") else {
            return Ok(());
        };
        let failed = matches!(job["state"].as_str(), Some("failed" | "interrupted"))
            && saved.job.as_ref().is_some_and(|stored| {
                stored.operation == "start" && job["id"] == stored.id.as_str()
            });
        // Older versions could persist Starting before handing the job to the broker.
        let abandoned = job["state"] != "running"
            && saved
                .job
                .as_ref()
                .is_none_or(|stored| stored.operation != "start")
            && saved.last_run.as_ref() == Some(&proposal.run);
        if !(failed || abandoned)
            || !matches!(fs::symlink_metadata(proposal.run.join("report.json")),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound)
        {
            return Ok(());
        }
        let mut next = saved.clone();
        next.proposal.as_mut().unwrap().phase = "ready".into();
        if next.last_run.as_ref() == Some(&proposal.run) {
            next.last_run = None;
        }
        self.store(&next)?;
        *saved = next;
        Ok(())
    }

    fn needs_settlement(s: &Saved, job: &serde_json::Value) -> bool {
        job["state"] == "completed"
            && s.job.as_ref().is_some_and(|j| {
                j.operation.starts_with("catalog:")
                    || (j.operation == "plan"
                        && s.proposal.as_ref().is_some_and(|p| p.phase == "planning"))
            })
    }

    pub(super) fn present_job(
        &self,
        saved: &Saved,
        mut job: serde_json::Value,
    ) -> serde_json::Value {
        if Self::needs_settlement(saved, &job) {
            let failure = self.advance_error.lock().ok().and_then(|error| {
                error
                    .as_ref()
                    .filter(|(id, _)| job["id"] == id.as_str())
                    .cloned()
            });
            if let Some((_, error)) = failure {
                job["state"] = "failed".into();
                job["error"] = error.into();
            } else {
                job["state"] = "running".into();
            }
        }
        job
    }

    pub(super) fn observe_settlement(
        &self,
        s: &Saved,
        job: &serde_json::Value,
    ) -> Result<Option<Settlement>, String> {
        if !Self::needs_settlement(s, job) {
            return Ok(None);
        }
        if s.job.as_ref().is_some_and(|j| j.operation == "plan") {
            let mut p = s.proposal.clone().unwrap();
            if p.directory.join("replan-base.json").exists() {
                let base: serde_json::Value = read(&p.directory.join("replan-base.json"))?;
                p.workspace = Some(PathBuf::from(
                    base["workspace"]
                        .as_str()
                        .ok_or("missing re-plan workspace")?,
                ));
                p.repository_base = base["repository_base"]
                    .as_str()
                    .ok_or("missing re-plan base")?
                    .into();
            }
            let mut plan: Plan = read(&p.directory.join("plan.json"))?;
            if plan.goal != s.config.goal
                || profiles::execution_view(&plan.agents)?
                    != profiles::execution_view(&s.config.profiles)?
            {
                return Err(
                    messages::text("native.planner_changed_registered_profiles_or_goal").into(),
                );
            }
            plan.workspace_mode = s.config.workspace_mode;
            plan.validate()?;
            let slug_exclude = p
                .slug
                .as_ref()
                .filter(|v| crate::slugs::is_placeholder(v))
                .and_then(|_| Repository::open(&s.config.repository).ok())
                .and_then(|repo| crate::slugs::git_exclude_path(&repo).ok());
            Ok(Some(Settlement::Plan {
                plan,
                proposal: Box::new(p),
                slug_exclude,
            }))
        } else {
            let profiles: Vec<AgentProfile> = read(&self.broker.dir.join("profiles.json"))?;
            validate_profiles(&profiles)?;
            let mut expected = s.config.profiles.clone();
            for (a, b) in expected.iter_mut().zip(&profiles) {
                a.catalog = b.catalog.clone();
            }
            if serde_json::to_vec(&expected).map_err(|e| e.to_string())?
                != serde_json::to_vec(&profiles).map_err(|e| e.to_string())?
            {
                return Err(messages::text(
                    "native.discovery_changed_registered_execution_settings",
                )
                .into());
            }
            Ok(Some(Settlement::Catalog(profiles)))
        }
    }

    pub(super) fn apply_settlement(
        &self,
        s: &mut Saved,
        settlement: Option<Settlement>,
    ) -> Result<(), String> {
        match settlement {
            Some(Settlement::Plan {
                plan,
                mut proposal,
                slug_exclude,
            }) => {
                if proposal.directory.with_extension("stop.request").exists() {
                    return Ok(());
                }
                write(&proposal.directory.join("review.json"), &plan)?;
                let mut next = s.clone();
                proposal.phase = "ready".into();
                slug::adopt_planned_slug(
                    &mut next.config,
                    &self.broker.dir,
                    &mut proposal,
                    slug_exclude.as_deref(),
                )?;
                if let Some(slug) = &proposal.slug {
                    let root = crate::slugs::root(
                        &next.config.repository,
                        &self.broker.dir,
                        &next.config.name,
                        slug,
                    );
                    proposal.slug_phase = crate::slug_progress::progress(&root)["current_phase"]
                        .as_str()
                        .map(str::to_owned);
                }
                next.proposal = Some(*proposal);
                self.store(&next)?;
                *s = next;
                crate::messenger::notify_plan(
                    &self.broker.dir,
                    &s.config.messenger,
                    &s.config.name,
                    &s.config.goal,
                    plan.tasks.len(),
                );
                self.continue_unchanged_phase(s)?;
            }
            Some(Settlement::Catalog(profiles)) => {
                let mut next = s.clone();
                next.config.profiles = profiles;
                next.job = None;
                self.store(&next)?;
                *s = next;
            }
            None => (),
        }
        Ok(())
    }
}
