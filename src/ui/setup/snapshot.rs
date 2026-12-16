use super::*;
impl Startup {
    pub(super) fn snapshot_state(
        &self,
        saved: &Saved,
        job: &serde_json::Value,
        metadata_job: &serde_json::Value,
        icons: bool,
        mcp_result: bool,
        quota_refresh_last: &std::collections::BTreeMap<String, u64>,
    ) -> Result<serde_json::Value, String> {
        let mut config = serde_json::to_value(&saved.config).map_err(|e| e.to_string())?;
        for p in config["profiles"]
            .as_array_mut()
            .ok_or(crate::ui::messages::text("native.invalid_registry"))?
        {
            p.as_object_mut().unwrap().remove("environment");
        }
        let proposal = if let Some(p) = &saved.proposal {
            let path = p.directory.join("review.json");
            let mut value = serde_json::to_value(p).map_err(|e| e.to_string())?;
            if path.exists() {
                let plan: Plan = read(&path)?;
                let digest =
                    workflow::digest(&serde_json::to_vec(&plan).map_err(|e| e.to_string())?);
                // GitHub #210: what each task will run with, so the review shows facts and not defaults.
                let profiles: Vec<serde_json::Value> = plan
                    .tasks
                    .iter()
                    .map(|task| {
                        plan.agents
                            .iter()
                            .find(|agent| agent.id == task.agent)
                            .and_then(|agent| crate::task_profile::resolve(agent, task).ok())
                            .map_or(serde_json::Value::Null, |r| {
                                serde_json::json!({"task_type":r.task_type,"model":r.model,"effort":r.options.get("effort"),"warnings":r.warnings,"fallback":task.fallback_for(&plan.agents).ok().flatten(),"fallback_explicit":task.fallback.is_some()})
                            })
                    })
                    .collect();
                let mut public = serde_json::to_value(plan).map_err(|e| e.to_string())?;
                for agent in public["agents"].as_array_mut().unwrap() {
                    agent.as_object_mut().unwrap().remove("environment");
                }
                if p.directory.join("replan.json").exists() {
                    value["replan"] =
                        crate::phase_replan::metadata(&p.directory.join("replan.json"))?;
                }
                value["automatic_continuation"] =
                    p.directory.join("auto-consent.json").exists().into();
                value["plan"] = public;
                value["digest"] = digest.into();
                value["task_profiles"] = profiles.into();
            }
            value
        } else {
            serde_json::Value::Null
        };
        // GitHub #326: agents whose coordinator chat would be refused, with the reason, shown while configuring.
        let chat_blockers: std::collections::BTreeMap<_, _> = saved
            .config
            .profiles
            .iter()
            .filter_map(|p| {
                crate::coordinator::read_only_args(p, "prompt.txt")
                    .err()
                    .map(|reason| (p.id.clone(), reason))
            })
            .collect();
        // GitHub #341: agents whose configuration probably needs more, as message ids the page renders.
        let permission_store = crate::state::Store::open(self.broker.dir.join("state.sqlite"))?;
        let config_hints: std::collections::BTreeMap<_, _> = saved
            .config
            .profiles
            .iter()
            .filter_map(|p| {
                crate::protocol::claude_permissions::configuration_hint(p, &permission_store)
                    .or_else(|| p.configuration_hint())
                    .map(|hint| (p.id.clone(), hint))
            })
            .collect();
        let quotas = self.quota_snapshot(saved)?;
        let language = crate::ui::language::load();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs() as i64;
        let quota_badges = crate::quota::badges(&quotas, &language, now);
        let quota_indicators =
            crate::quota::indicators(&quotas, &saved.config.profiles, &language, now);
        let quota_refresh_due = crate::quota::due_by_profile(
            &saved.config.profiles,
            quota_refresh_last,
            &quotas,
            (now as u64) * 1000,
        );
        let identity = super::identity::repository_identity(&saved.config.repository);
        let last_run = self.last_run(saved);
        let report = last_run.as_ref().and_then(|run| workflow::load(run).ok());
        let session_revision = last_run
            .as_deref()
            .zip(report.as_ref())
            .map(|(run, report)| super::sessions::session_revision(run, report));
        let mut snapshot = serde_json::json!({"revision":self.revision(saved)?,"chat_revision":self.chat_revision(saved)?,"config":config,"proposal":proposal,"job":job,"quota_job":if metadata_job["kind"].as_str().is_some_and(|k|k.starts_with("quota:")){metadata_job.clone()}else{serde_json::Value::Null},"metadata_job":metadata_job,"metadata_queue":saved.metadata_queue,"root":self.broker.dir,"templates":defaults()?.profiles,"run_available":match saved.proposal.as_ref().filter(|p|p.phase=="starting"){Some(p)=>p.run.join("report.json").exists(),None=>last_run.is_some()},"run_state":report.as_ref().map(|report|&report.state),"session_revision":session_revision,"quotas":quotas,"quota_badges":quota_badges,"quota_indicators":quota_indicators,"chat_blockers":chat_blockers,"config_hints":config_hints,"quota_refresh_due":quota_refresh_due,"slugs":self.slug_snapshot(saved),"repository_identity":identity,"plan_rules_global":crate::plan_rules::current(None),"language":language,"mcp_result":if mcp_result {self.mcp_result(saved,job)?}else{serde_json::Value::Null},"mcp_catalogs":if mcp_result {self.mcp_catalogs(saved)}else{serde_json::Value::Null},"mcp_progress":self.mcp_progress(saved,job),"imports":saved.imports,"source_notes":self.source_notes(saved),"workspace_blank":crate::ui::workspaces::is_blank(&saved.config.name,&saved.config.goal,&saved.config.repository,saved.proposal.is_some()||saved.last_run.is_some())});
        snapshot["phase_block"] = last_run
            .as_deref()
            .and_then(|run| self.phase_block_for(run))
            .unwrap_or_default();
        snapshot["repository_busy"] = self
            .repository_busy(saved, report.as_ref())
            .unwrap_or(false)
            .into();
        if snapshot["job"]["kind"] == "plan"
            && let Some(p) = &saved.proposal
        {
            snapshot["job"]["output"] = jobs::activity(&p.directory.join("process"));
        }
        let mut chat_job = self.chat_job(saved)?;
        // GitHub #514: a running chat shows what its CLI is doing and when it last wrote.
        if chat_job["state"] == "running"
            && let Some(log) = chat_job["log"].as_str().map(std::path::PathBuf::from)
        {
            chat_job["output"] = jobs::activity(&log);
            chat_job["progress"] = serde_json::Value::Array(chat_progress::items(&log));
        }
        snapshot["chat"] = self.chat_snapshot(saved, &chat_job);
        snapshot["chat_job"] = chat_job;
        snapshot["optimize"] = self.optimize_snapshot(saved, job);
        if icons {
            snapshot["icons"] = serde_json::json!(crate::icons::icon_map(
                saved.config.profiles.iter().map(|p| p.parser),
            ));
        }
        Ok(snapshot)
    }
}
