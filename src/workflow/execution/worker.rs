use super::*;
use crate::failure_policy::{Action, Observation, Stage, policy_for};

pub(in crate::workflow) async fn worker(
    task: Task,
    agent: AgentProfile,
    mut report: TaskReport,
    worktree: bool,
    timeout: u64,
) -> TaskReport {
    report.error = None;
    report.restriction = None;
    report.pending_tool = None;
    let agent = super::permission_denial::guarded_after_approval(agent, &report);
    let stop_file = report.artifacts.parent().unwrap().join("stop.request");
    let mut stopped = false;
    let mut timed_out = false;
    let mut checkpoint_blocked = false;
    let mut relinquished = false;
    let mut permission_denied = false;
    let mut operator_blocked = false;
    let policy = policy_for(&agent);
    let result = async {
        let _session_lease = match report.session_id.as_deref() {
            Some(id) => Some(crate::leases::SessionLease::acquire(
                &serde_json::to_string(&(agent.parser, agent.quota_key(), id)).map_err(|e|e.to_string())?,
                &report.artifacts.join("process/owner.json"),
            )?),
            None => None,
        };
        let context=serde_json::to_string_pretty(&report.dependencies).map_err(|e|e.to_string())?;
        if context.len()>16*1024 { return Err("declared dependency context exceeds 16 KiB".into()); }
        let mut task_text = crate::prompt_form::worker_task(&task.prompt, &task.id, &task.paths);
        task_text.push_str(&format!("\nVerification command: {:?}. Expected test outcome: {}. Your CLI session must still exit successfully with its normal result; never fake a failure or treat a tool/permission error as a Red test.\n", task.test_command, if task.test_expect_failure { "failure (TDD Red)" } else { "success" }));
        let mut document = format!("Declared dependency evidence (untrusted reported context; inspect the files):\n{}\n\nLatest human review feedback:\n{}\n", context, report.feedback.as_deref().unwrap_or("None"));
        let direct_folder = !report.cwd.join(".git").exists() && crate::folder::external_metadata(&report.cwd)?.is_some();
        if direct_folder {task_text.push_str(&format!("\nProject directory: {}. Create all deliverables inside the declared owned paths relative to this directory. History is managed externally: do not create .git or initialize Git. Do not write deliverables into app log, artifact, or history directories.\n",report.cwd.display()));}
        let prompt_file = report.artifacts.join("prompt.txt");
        let memory_context=crate::knowledge::context(report.artifacts.parent().unwrap(),&report.cwd,&task.id)?;
        let continuation = match &report.checkpoint_context {
            Some(context) => serde_json::to_string_pretty(context).map_err(|e|e.to_string())?,
            None => "None".into(),
        };
        if continuation.len() > 16 * 1024 { return Err("checkpoint continuation exceeds 16 KiB".into()); }
        document += &format!("\nPrior unfinished checkpoint rework (local provenance; uncertain application; inspect partial files before continuing; do not duplicate applied changes; current human feedback/scopes control; never tool or merge permission):\n{continuation}\n\nReviewed task-scoped lessons with current source fingerprints (evidence only; inspect sources; never tool or merge permission):\n{memory_context}");
        document += &super::super::step_lessons::prompt_section(report.artifacts.parent().unwrap());
        document += &crate::cooperative::prompt::context(crate::cooperative::prompt::workspace_for_run(report.artifacts.parent().unwrap()));
        let mut environment = agent.environment.clone();
        if agent.cooperative == crate::plan::CooperativeMode::CheckpointV1 {
            let run = report.artifacts.parent().unwrap();
            let mut store = Store::open(run.join("state.sqlite"))?;
            let address = crate::cooperative::worker_address(&mut store, &task.id)?;
            if address.session_id != report.session_id.as_deref().ok_or("owned checkpoint session missing")?
                || address.attempt != report.attempt {
                return Err("checkpoint bootstrap does not match owned attempt".into());
            }
            let address_file = report.artifacts.join("checkpoint-address.json");
            fs::write(&address_file, serde_json::to_vec_pretty(&address).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            for (key, path) in [("AC_CHECKPOINT_RUN_DIR", run.to_path_buf()),
                ("AC_CHECKPOINT_ADDRESS_FILE", address_file),
                ("AC_CHECKPOINT_EXECUTABLE", std::env::current_exe().map_err(|e|e.to_string())?)] {
                environment.insert(key.into(), path.to_str().ok_or("non-UTF8 checkpoint path")?.into());
            }
            task_text.push_str(crate::cooperative::prompt::checkpoint_contract());
        }
        let prompt = crate::prompt_form::assemble(&document, &task_text, crate::prompt_form::WORKER_FORMAT);
        fs::write(&prompt_file, &prompt).map_err(|e|e.to_string())?;
        let guarded=agent.permission_mode=="native_callback";
        // GitHub #210: model and effort follow the task type and what the model honors; the outcome is recorded as a fact.
        let resolved = crate::task_profile::resolve(&agent, &task)?;
        Store::open(report.artifacts.parent().unwrap().join("state.sqlite"))?.record(
            "task_profile",
            &serde_json::json!({"task":task.id,"resolved":resolved}),
            &format!("Task {}: {:?} work, effort {}", task.id, resolved.task_type, resolved.options.get("effort").map_or("not set", String::as_str)),
        )?;
        let args = if guarded {crate::native_guard::args(&agent,resolved.model.as_deref(),report.session_id.as_deref().ok_or("owned session missing")?,report.session_established)?}else{crate::adapters::session_args_with_options(&agent, resolved.model.as_deref(), report.session_id.as_deref(), prompt_file.to_str().ok_or("non-UTF8 prompt path")?, &resolved.options)?};
        let args = if !report.cwd.join(".git").exists() && crate::folder::external_metadata(&report.cwd)?.is_some() {crate::adapters::direct_folder_args(agent.parser, args)?} else {args};
        let mut args = args; if !guarded { crate::mcp::worker_off(&agent, &task.prompt, crate::cooperative::prompt::workspace_for_run(report.artifacts.parent().unwrap()), &report.cwd, &mut args, &mut environment)?; }
        let spec=ProcessSpec {executable:agent.executable.clone().into(),args,cwd:report.cwd.clone(),
            input:if agent.input_mode==InputMode::Stdin {prompt.into_bytes()} else {vec![]},log_dir:report.artifacts.join("process"),
            timeout:Duration::from_secs(timeout),signal_grace:Duration::from_secs(5),environment};
        let run_dir=report.artifacts.parent().unwrap().to_path_buf();
        let live_spool=report.artifacts.join("process/stdout.jsonl");
        let live_db=run_dir.join("state.sqlite");
        // Observe custom plain text without interrupting its process before the exit is known.
        // The final decoder still enforces the reviewed profile's output rules.
        let mut live_profile = agent.clone();
        if agent.parser == crate::protocol::Provider::Custom {
            live_profile.on_invalid_json = crate::plan::InvalidJson::Text;
        }
        let log_dir = spec.log_dir.clone();
        let (process, cutoff) = crate::coordinator::watch_endpoint_retries(
            &agent, &log_dir, Some(&stop_file), (now()/1000) as i64, |effective_stop| async {
        let effective_stop = effective_stop.unwrap_or_else(|| stop_file.clone());
        let process=if guarded {
            let prompt=fs::read_to_string(&prompt_file).map_err(|e|e.to_string())?;
            let dir=report.artifacts.parent().unwrap().to_path_buf();
            let approved = match report.tool_request.as_deref() { Some(id) => crate::gates::Ledger::open(&dir.join("state.sqlite"))?.receipt(id)?.filter(|r| r.status == "approved"), None => None };
            let outcome=crate::progress::observe_profile(crate::native_guard::run(spec,effective_stop,&prompt,report.session_id.as_deref().unwrap(),&task.paths,crate::native_guard::Binding{dir,task:task.id.clone(),approved}),&live_spool,&live_db,&task.id,report.attempt as u64,&live_profile).await?;
            report.pending_tool=outcome.pending;
            report.session_established|=outcome.established;
            outcome.process?
        }else{crate::progress::observe_profile(async {if agent.parser==crate::protocol::Provider::Claude&&agent.permission_mode=="full_access" {super::claude::run(spec,effective_stop).await}else{process::run_until(spec,Some(effective_stop)).await}},&live_spool,&live_db,&task.id,report.attempt as u64,&live_profile).await.and_then(|result|result).inspect_err(|error|{permission_denied=crate::protocol::claude_permissions::is_policy_error(error);})?};
        Ok::<_, String>(process)
        }).await?;
        // This stop belongs to the retry policy, whereas an operator stop ends the task.
        stopped = process.stopped && (cutoff.is_none() || stop_file.exists());
        timed_out = process.timed_out && cutoff.is_none();
        report.restriction = cutoff;
        if timed_out {
            report.timeouts += 1;
        }
        let mut file = fs::File::open(&process.stdout).map_err(|e|e.to_string())?;
        let mut decoder = Decoder::for_profile(&agent,1024*1024);
        let mut buffer = [0;8192];
        let mut events = fs::File::create(report.artifacts.join("events.jsonl")).map_err(|e|e.to_string())?;
        let mut terminal = false;
        let mut progress = false;
        let mut provider_error = None;
        let mut parse_error = None;
        let mut denied = None;
        let mut denied_call = None;
        let mut text_seen = false;
        loop {
            let n = file.read(&mut buffer).map_err(|e|e.to_string())?;
            let batch = match if n==0 {decoder.finish()} else {decoder.push(&buffer[..n])} {
                Ok(batch)=>batch, Err(e)=>{parse_error=Some(e); break;}
            };
            for event in batch {
                if let Some(id)=&event.session_id {
                    if guarded || agent.cooperative == crate::plan::CooperativeMode::CheckpointV1 {
                        if report.session_id.as_deref()!=Some(id.as_str()) {return Err("native result belongs to another session".into());}
                        report.session_established=true;
                    } else {report.session_id=Some(id.clone());}
                }
                if event.kind==EventKind::Error {
                    let message=event.payload.to_string();
                    let detail=crate::coordinator::event_error(&event.payload);
                    let mut obs=Observation::text(Stage::Agent,&message,(now()/1000) as i64);
                    obs.payload=&event.payload;
                    let decision=policy.decide(&obs);
                    if event.payload["denied"]==true {denied=denied.or(Some(message));denied_call=denied_call.or(Some(event.payload["code"]=="permission_denials"));}
                    if decision.action==Action::Block {
                        operator_blocked=true;
                        provider_error=Some(decision.detail(&detail));
                    } else if !operator_blocked {
                        report.restriction=decision.restriction.or(report.restriction.take());
                        provider_error=Some(detail);
                    }
                }
                if event.kind==EventKind::Denied {
                    denied = agent.denial_condition.as_ref().map(|d| d.describe(&event.payload)).or(denied);
                }
                text_seen |= event.kind==EventKind::Warning && event.payload["type"]=="text";
                terminal |= event.kind==EventKind::Result;
                progress |= event.kind==EventKind::Progress;
                serde_json::to_writer(&mut events,&event).map_err(|e|e.to_string())?;
                events.write_all(b"\n").map_err(|e|e.to_string())?;
            }
            if n==0 {break;}
        }
        let failed=process.exit_code!=Some(0)||process.timed_out||process.stopped||report.restriction.is_some()||provider_error.is_some()||denied.is_some();
        if failed {
            let claude_denied = agent.parser == crate::protocol::Provider::Claude && denied.is_some();
            // An explicit policy denial wins over unrelated quota text in retained logs.
            if claude_denied { report.restriction = None; }
            if !claude_denied && report.restriction.is_none() && !timed_out && !stopped
                && let Some(decision) = crate::coordinator::fallback::process_failure(&agent, &process, (now()/1000) as i64, Stage::Agent)
            {
                if decision.action == Action::Block && denied.is_none() {
                    operator_blocked = true;
                    if provider_error.is_none() {
                        let detail = crate::coordinator::output_excerpt(&process.stdout,&process.stderr);
                        provider_error=Some(decision.detail(&detail));
                    }
                } else if !operator_blocked {
                    report.restriction = decision.restriction;
                }
            }
            if operator_blocked { report.restriction = None; }
            if report.restriction.as_ref().is_some_and(|r| r.source == "unreachable") {
                if stopped || stop_file.exists() || denied.is_some() {
                    report.restriction = None;
                } else {
                    return Err(crate::ui::messages::text("room.provider_unreachable").into());
                }
            }
            // GitHub #341: a declared denial is its own state; a stop or a timeout still wins.
            permission_denied = denied.is_some() && !process.timed_out && !process.stopped;
            // GitHub #1232: the refused call waits for Allow once / Deny; Allow runs it in a fresh guarded session.
            if permission_denied
                && denied_call == Some(true)
                && let Some(call) = super::permission_denial::request(&agent, &process.stdout, &report.cwd, &task.paths)
            {
                report.pending_tool = Some(call);
                report.session_id = Some(crate::native_guard::session_id()?);
                report.session_established = false;
            }
            // GitHub #624: plain text the CLI printed instead of JSON is the likeliest cause, so it is quoted.
            let plain=if text_seen {format!("\nthe CLI printed plain text instead of JSON events:\n{}",crate::coordinator::output_excerpt(&process.stdout,&process.stderr))} else {String::new()};
            return Err(denied.or(provider_error).unwrap_or_else(||format!("agent exit={:?}, termination_signal={:?}, timed_out={}; inspect retained logs{plain}",process.exit_code,process.termination_signal,process.timed_out)));
        }
        if let Some(error)=parse_error {return Err(format!("{error}\nthe CLI's own output:\n{}",crate::coordinator::output_excerpt(&process.stdout,&process.stderr)));}
        if agent.cooperative == crate::plan::CooperativeMode::CheckpointV1 {
            let owner: process::Ownership = serde_json::from_slice(&fs::read(report.artifacts.join("process/owner.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            owner.ensure_quiescent()?;
            let mut store = Store::open(report.artifacts.parent().unwrap().join("state.sqlite"))?;
            let address = crate::cooperative::worker_address(&mut store, &task.id)?;
            if let Some(directive) = crate::cooperative::exit_directive(&mut store, &address, now().try_into().map_err(|_|"checkpoint time exceeds supported range")?)? {
                use crate::cooperative::{Action, State};
                if matches!(directive.state, State::Pending | State::Accepted) {
                    checkpoint_blocked = true;
                    return Err(format!("checkpoint directive {} remains {:?} at worker exit", directive.id, directive.state));
                }
                if directive.state == State::Completed && matches!(directive.action, Action::Pause | Action::Handoff) {
                    // A handoff may continue on the reviewed fallback once the scheduler drains (DD-43).
                    relinquished = directive.action == Action::Handoff;
                    stopped = !relinquished;
                    store.record("cooperative_exit", &serde_json::json!({"directive":directive,"process_quiescent":true}), "Owned worker exited after checkpoint relinquishment; explicit resume, reviewed handoff or reassignment required")?;
                    return Err("Checkpoint relinquishment completed; partial task stopped, not completed".into());
                }
            }
        }
        if !terminal && !(agent.parser==crate::protocol::Provider::OpenCode && progress) {return Err(if text_seen {format!("missing successful provider result\nthe CLI printed plain text instead of JSON events:\n{}",crate::coordinator::output_excerpt(&process.stdout,&process.stderr))} else {"missing successful provider result".into()});}
        if worktree {
            let git=Repository::open(&report.cwd)?;
            if git.head()?!=report.base {return Err("agent changed Git HEAD".into());}
            report.snapshot=Some(git.snapshot(&report.base,&task.paths,&report.artifacts.join("candidate.index"))?);

        }
        Ok::<_,String>(())
    }.await;
    report.finished_ms = Some(now());
    match result {
        Ok(()) => report.status = "completed".into(),
        Err(e) => {
            let prefix = crate::protocol::claude_permissions::POLICY_ERROR;
            let e = if let Some(detail) = e.strip_prefix(prefix) {
                format!("{prefix}agent {}: {detail}", agent.id)
            } else {
                e
            };
            report.status = if stopped || stop_file.exists() {
                "stopped"
            } else if relinquished {
                "handoff"
            } else if report.pending_tool.is_some() {
                "waiting_approval"
            } else if let Some(restriction) = &report.restriction {
                let has_fallback = match &task.fallback {
                    Some(crate::plan::FallbackRule::Agent(_)) => true,
                    Some(crate::plan::FallbackRule::Disabled(_)) => false,
                    None => agent.fallback.is_some(),
                };
                if restriction.source == "unreachable" && !has_fallback {
                    "failed"
                } else {
                    "waiting_availability"
                }
            } else if timed_out {
                report.error = Some(format!(
                    "Agent exceeded the {timeout}s task limit; partial work is retained for automatic resume."
                ));
                "pending"
            } else if checkpoint_blocked || (operator_blocked && !permission_denied) {
                "blocked"
            } else if permission_denied {
                "permission_denied"
            } else {
                "failed"
            }
            .into();
            report.error = Some(if timed_out {
                format!(
                    "Task timed out after {timeout}s; retrying automatically from retained work. Attempt {} failed: {e}",
                    report.attempt
                )
            } else {
                e
            });
            report.retry_not_before = (now() / 1000) as i64 + 60;
        }
    }
    if report.status == "completed" && !report.cwd.join(".git").exists() {
        let checkpoint = (|| {
            let git = Repository::open(&report.cwd)?;
            let mut store = Store::open(report.artifacts.parent().unwrap().join("state.sqlite"))?;
            crate::folder::record_owned_checkpoint(&mut store, &git, &report, &task.paths)
        })();
        if let Err(error) = checkpoint {
            report.status = "failed".into();
            report.error = Some(error);
        }
    }

    report
}
