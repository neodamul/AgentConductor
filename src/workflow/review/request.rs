use super::*;

mod evidence;
mod reproposal;
pub(in crate::workflow) use reproposal::review_as;

pub async fn review(
    dir: &Path,
    coordinator: &str,
    apply: bool,
) -> Result<crate::coordinator::ReviewProposal, String> {
    Ok(
        review_with(dir, coordinator, None, apply, None, RepairPass::Off)
            .await?
            .proposal,
    )
}

/// DD-182: a review round that also carries the operator's request.
pub(in crate::workflow) async fn review_request(
    dir: &Path,
    profile: AgentProfile,
    request: &str,
) -> Result<crate::coordinator::ReviewProposal, String> {
    let id = profile.id.clone();
    Ok(review_with(
        dir,
        &id,
        Some(profile),
        true,
        Some(request),
        RepairPass::Off,
    )
    .await?
    .proposal)
}

enum RepairPass<'a> {
    Off,
    First,
    Retry(&'a Reproposal),
}

struct Reproposal {
    reason: String,
    binding: String,
    round: u32,
}

struct ReviewResult {
    proposal: crate::coordinator::ReviewProposal,
    refusal: Option<Reproposal>,
}

async fn review_with(
    dir: &Path,
    coordinator: &str,
    given: Option<AgentProfile>,
    apply: bool,
    operator: Option<&str>,
    pass: RepairPass<'_>,
) -> Result<ReviewResult, String> {
    let _lock = Lock::acquire(dir)?;
    let mut report = load(dir)?;
    if let RepairPass::Retry(previous) = pass
        && previous.round != report.review_round
    {
        return Err("run or review changed before the amendment re-proposal".into());
    }
    editable(&report)?;
    if report.state == "stopped" || dir.join("stop.request").exists() {
        return Err("run is stopped; inspect retained evidence or explicitly resume before launching a reviewer".into());
    }
    if report.review_round >= 3 && operator.is_none() {
        return Err(
            "three coordinator review rounds exhausted; use human feedback or reassignment".into(),
        );
    }
    let profile = match given {
        Some(profile) => profile,
        None => report
            .plan
            .agents
            .iter()
            .find(|a| a.id == coordinator)
            .ok_or("coordinator is not registered")?
            .clone(),
    };
    let round = report.review_round + 1;
    let artifacts = dir.join(format!("review-{round}"));
    let mut coordinators = crate::coordinator::fallback::Chain::run(dir, &report, &profile)?;
    let initial = coordinators.select()?;
    let mut repository_lease = crate::leases::WorkspaceLease::acquire(&report.repo, dir)?;
    validate_checkpoints(&report, dir)?;
    let (bundle, evidence_ids) = evidence::bundle(dir, &report)?;
    let source_binding = review_binding(&report)?;
    let evidence_hash = digest(&serde_json::to_vec(&bundle).map_err(|e| e.to_string())?);
    let retry_binding = digest(format!("{source_binding}:{evidence_hash}").as_bytes());
    let mut sources = vec![];
    collect_review_sources(&bundle, &mut sources);
    let prompt = crate::prompt_form::review(
        operator,
        &serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?,
    );
    let prompt = match pass {
        RepairPass::Retry(previous) => {
            if previous.binding != retry_binding {
                return Err("run or evidence changed before the amendment re-proposal".into());
            }
            crate::prompt_form::with_previous_reply(&prompt, &previous.reason)
        }
        _ => prompt,
    };
    if prompt.len() > 128 * 1024 {
        return Err("review context exceeds 128 KiB; reduce excerpts/scopes".into());
    }
    let previous_state = report.state.clone();
    let verified = candidate_verified(&report) || pending_red_review(&report);
    let task_ids = report
        .tasks
        .iter()
        .map(|t| t.id.clone())
        .collect::<Vec<_>>();
    let mut store = Store::open(dir.join("state.sqlite"))?;
    report.state = "running".into();
    report.review_round = round;
    report.review_error = None;
    save(&mut store, dir, &report)?;
    repository_lease.claim()?;
    store.record("review_start",&serde_json::json!({"coordinator":initial.profile.id,"round":round,"artifacts":artifacts,"evidence_sha256":evidence_hash}),"Coordinator claimed a frozen evidence review; merge remains human controlled")?;
    let mut acting = coordinator.to_owned();
    let result = crate::coordinator::fallback::run_read_only(
        &mut coordinators,
        crate::coordinator::JsonRun {
            cwd: &report.verification_cwd,
            dir: &artifacts,
            prompt: &prompt,
            field: "revisions",
            stop_file: Some(dir.join("stop.request")),
            timeout: Duration::from_secs(1800),
        },
        |selection| {
            acting.clone_from(&selection.profile.id);
            if let Some(switch) = &selection.switch {
                store.record(
                    "coordinator_fallback",
                    &serde_json::to_value(switch).map_err(|e| e.to_string())?,
                    "Coordinator review switched to an available reviewed fallback",
                )?;
            }
            Ok(())
        },
        |attempt| {
            let bytes = fs::read(attempt.join("process/owner.json")).map_err(|e| e.to_string())?;
            let owner: process::Ownership =
                serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            owner.ensure_quiescent()?;
            validate_checkpoints(&report, dir)
        },
    )
    .await
    .and_then(|(_, value)| {
        serde_json::from_value::<crate::coordinator::ReviewProposal>(value)
            .map_err(|e| e.to_string())
    })
    .and_then(|proposal| {
        proposal.validate(&task_ids, &evidence_ids, verified || operator.is_some())?;
        Ok(proposal)
    });
    if artifacts.exists() {
        fs::write(
            artifacts.join("evidence.json"),
            serde_json::to_vec_pretty(&bundle).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    }
    let integrity = validate_checkpoints(&report, dir);
    let ownership = if artifacts.join("process").exists() {
        let owner = fs::read(artifacts.join("process/owner.json"))
            .map_err(|e| format!("review process ownership unknown: {e}"))
            .and_then(|bytes| {
                serde_json::from_slice::<process::Ownership>(&bytes).map_err(|e| e.to_string())
            });
        owner.and_then(|owner| owner.ensure_quiescent())
    } else {
        Ok(())
    };
    if let Err(error) = ownership {
        report.review_error = Some(error.clone());
        save(&mut store, dir, &report)?;
        return Err(error);
    }
    if let Err(error) = integrity {
        report.state = "failed".into();
        report.review_error = Some(error.clone());
        report.candidate = None;
        report.diff_hash = None;
        store.record(
            "approval",
            &serde_json::Value::Null,
            "Coordinator violated read-only preservation; approval revoked",
        )?;
        save(&mut store, dir, &report)?;
        return Err(error);
    }
    report.state = previous_state;
    if dir.join("stop.request").exists() {
        report.state = "stopped".into();
        store.record(
            "approval",
            &serde_json::Value::Null,
            "Stopped coordinator review revoked approval",
        )?;
    }
    match result.and_then(|proposal| {
        validate_red_acceptance(&report, &proposal)?;
        Ok(proposal)
    }) {
        Ok(proposal) => {
            fs::write(
                artifacts.join("proposal.json"),
                serde_json::to_vec_pretty(&proposal).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            report.latest_review = Some(proposal.clone());
            let proposal_hash = digest(&serde_json::to_vec(&proposal).map_err(|e| e.to_string())?);
            store.record("review_receipt",&serde_json::json!({"round":round,"coordinator":acting,"proposal":proposal,"proposal_sha256":proposal_hash,"binding":source_binding,"sources":sources}),"Saved review is bound to original task state and exact evidence hashes")?;
            store.record("coordinator_review",&serde_json::json!({"coordinator":acting,"round":round,"proposal":proposal,"artifacts":artifacts,"apply":apply}),"Validated coordinator quality opinion; no human approval created")?;
            if apply && report.state != "stopped" {
                let accepting_red = pending_red_review(&report)
                    && proposal.verdict == crate::coordinator::Verdict::Accept;
                let applied = apply_typed_review(
                    dir,
                    &mut report,
                    &proposal,
                    &mut store,
                    matches!(pass, RepairPass::First) && round < 3,
                );
                if accepting_red && let Err(error) = &applied {
                    report.review_error = Some(error.clone());
                    save(&mut store, dir, &report)?;
                }
                if let Some(refusal) = applied? {
                    save(&mut store, dir, &report)?;
                    return Ok(ReviewResult {
                        proposal,
                        refusal: Some(Reproposal {
                            reason: refusal,
                            binding: retry_binding,
                            round,
                        }),
                    });
                }
                store.record(
                    "review_applied",
                    &serde_json::json!({"round":round,"proposal_sha256":proposal_hash}),
                    "Operator enabled scoped coordinator revisions; no merge approval created",
                )?;
            }
            save(&mut store, dir, &report)?;
            Ok(ReviewResult {
                proposal,
                refusal: None,
            })
        }
        Err(error) => {
            report.review_error = Some(error.clone());
            store.record(
                "review_error",
                &serde_json::json!({"round":round,"error":error,"artifacts":artifacts}),
                "Coordinator review failed; prior task contracts retained",
            )?;
            save(&mut store, dir, &report)?;
            Err(error)
        }
    }
}
