use super::*;

pub(in crate::workflow) fn apply_typed_review(
    dir: &Path,
    report: &mut Report,
    proposal: &crate::coordinator::ReviewProposal,
    store: &mut Store,
    may_repropose: bool,
) -> Result<Option<String>, String> {
    let stopped = report.state == "stopped";
    match proposal.verdict {
        crate::coordinator::Verdict::Revise => {
            let prepared = match super::amendments::prepare(report, store, proposal)? {
                Ok(prepared) => prepared,
                Err(refusal) => {
                    let revision = &proposal.revisions[refusal.revision];
                    let retry = may_repropose && refusal.retryable;
                    super::amendments::record_refusal(store, revision, &refusal.reason, retry)?;
                    if retry {
                        let message = format!("Task {}: {}", revision.task, refusal.reason);
                        report.review_error = Some(message.clone());
                        return Ok(Some(message));
                    }
                    report.state = "blocked".into();
                    report.review_error = Some(format!(
                        "coordinator amendment needs a person: {}",
                        refusal.reason
                    ));
                    store.record(
                        "approval",
                        &serde_json::Value::Null,
                        "Coordinator amendment needs a person; run stopped",
                    )?;
                    return Ok(None);
                }
            };
            for (revision, amendment) in proposal.revisions.iter().zip(prepared) {
                let index = task_index(report, &revision.task)?;
                // DD-174: what the coordinator learned reaches the operator and later tasks.
                let cause = report.tasks[index]
                    .error
                    .clone()
                    .unwrap_or_else(|| proposal.summary.clone());
                let dir_lesson = |store: &mut Store, response: &str| {
                    super::step_lessons::note_scoped(
                        dir,
                        store,
                        &revision.task,
                        &cause,
                        response,
                        revision.share_app_wide,
                    )
                };
                dir_lesson(store, &revision.feedback)?;
                if let Some(prepared) = amendment {
                    super::amendments::apply(report, store, index, revision, prepared)?;
                }
                // A test command that cannot work in this project is replaced, and the change
                // is recorded because the operator approved the plan with the old one.
                if let Some(command) = &revision.test_command {
                    let old = std::mem::replace(
                        &mut report.plan.tasks[index].test_command,
                        command.clone(),
                    );
                    let response = format!(
                        "Replace test command {old:?} with {command:?}: {}",
                        revision.feedback
                    );
                    dir_lesson(store, &response)?;
                    store.record(
                        "test_command_revised",
                        &serde_json::json!({"task":revision.task,"from":old,"to":command,"reason":revision.feedback}),
                        "Coordinator replaced a test command that could not work in this project",
                    )?;
                }
                report.tasks[index].feedback = Some(revision.feedback.clone());
                report.tasks[index].restriction = None;
                invalidate(report, index, store)?;
            }
        }
        crate::coordinator::Verdict::Blocked => {
            report.state = "blocked".into();
            store.record(
                "approval",
                &serde_json::Value::Null,
                "Blocked quality review requires human intervention",
            )?;
        }
        crate::coordinator::Verdict::Accept if pending_red_review(report) => {
            let hash = digest(&serde_json::to_vec(proposal).map_err(|e| e.to_string())?);
            let mut accepted = report.clone();
            let mut tasks = vec![];
            for index in 0..report.tests.len() {
                if report.zero_exit_red(&report.tests[index]) {
                    tasks.push(&report.tests[index].task);
                    accepted.tests[index].red_review_sha256 = Some(hash.clone());
                }
            }
            accepted.state = "waiting_approval".into();
            accepted.error = None;
            if tasks.is_empty() || !candidate_verified(&accepted) {
                return Err("coordinator Red acceptance requires a complete candidate".into());
            }
            let fingerprint = super::super::approval::binding(dir, &accepted)?;
            if dir.join("stop.request").exists() {
                return Err("run stopped before coordinator Red acceptance".into());
            }
            store.record(
                "red_verification_accepted",
                &serde_json::json!({"tests": tasks, "proposal_sha256": hash, "fingerprint": fingerprint}),
                "Coordinator accepted frozen zero-exit Red test evidence",
            )?;
            *report = accepted;
        }
        crate::coordinator::Verdict::Accept => {}
    }
    if stopped {
        report.state = "stopped".into();
    }
    Ok(None)
}

pub fn apply_review(dir: &Path, expected: &str) -> Result<(), String> {
    let _lock = Lock::acquire(dir)?;
    let mut report = load(dir)?;
    editable(&report)?;
    let _repository_lease = crate::leases::WorkspaceLease::acquire(&report.repo, dir)?;
    validate_checkpoints(&report, dir)?;
    let mut store = Store::open(dir.join("state.sqlite"))?;
    let receipt = store.document("review_receipt")?;
    if receipt["proposal_sha256"] != expected || receipt["binding"] != review_binding(&report)? {
        return Err("review proposal or frozen inputs changed; application refused".into());
    }
    if store
        .document("review_applied")
        .is_ok_and(|v| v["round"] == receipt["round"] && v["proposal_sha256"] == expected)
    {
        return Err("review proposal was already applied".into());
    }
    for source in receipt["sources"]
        .as_array()
        .ok_or("missing review evidence sources")?
    {
        let path = source["path"]
            .as_str()
            .ok_or("invalid review evidence path")?;
        if source["sha256"] != file_digest(Path::new(path))? {
            return Err("review evidence changed; application refused".into());
        }
    }
    let proposal: crate::coordinator::ReviewProposal =
        serde_json::from_value(receipt["proposal"].clone()).map_err(|e| e.to_string())?;
    if digest(&serde_json::to_vec(&proposal).map_err(|e| e.to_string())?) != expected {
        return Err("saved review proposal content changed".into());
    }
    proposal.validate(
        &report
            .tasks
            .iter()
            .map(|t| t.id.clone())
            .collect::<Vec<_>>(),
        &known_review_evidence(&report),
        candidate_verified(&report) || pending_red_review(&report),
    )?;
    validate_red_acceptance(&report, &proposal)?;
    apply_typed_review(dir, &mut report, &proposal, &mut store, false)?;
    store.record(
        "review_applied",
        &serde_json::json!({"round":receipt["round"],"proposal_sha256":expected}),
        "Human applied the exact saved scoped review; no additional model call or merge approval",
    )?;
    save(&mut store, dir, &report)
}
