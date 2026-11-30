//! #943: automatic merge uses the same exact candidate/evidence binding as human approval.
use super::*;

pub fn set_auto_merge(dir: &Path, enabled: bool, plan: &Plan) -> Result<(), String> {
    if dir.join("report.json").exists() {
        ensure_goal_mutable(&load(dir)?)?;
    }
    let value = serde_json::json!({"enabled":enabled,"plan_digest":digest(&serde_json::to_vec(plan).map_err(|e|e.to_string())?)});
    let path = dir.with_extension("auto-merge.json");
    let pending = path.with_extension(format!("{}.pending", crate::native_guard::session_id()?));
    fs::write(
        &pending,
        serde_json::to_vec(&value).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    fs::rename(pending, path).map_err(|e| e.to_string())
}

pub fn automatic_merge(dir: &Path) -> Result<bool, String> {
    let consent: serde_json::Value = match fs::read(dir.with_extension("auto-merge.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.to_string()),
    };
    if consent["enabled"] != true {
        return Ok(false);
    }
    let result = merge_under_consent(dir, &consent);
    match &result {
        Ok(true) => record_phase_automation(
            dir,
            "merged",
            None,
            "Verification passed under the recorded opt-in",
        ),
        Err(reason) => record_phase_automation(dir, "paused", None, reason),
        Ok(false) => {}
    }
    result
}

pub fn automatic_review_blocked(report: &Report) -> bool {
    // A reviewed zero-exit Red result is an exception that still needs human merge approval.
    report
        .tests
        .iter()
        .any(|test| test.red_review_sha256.is_some())
        || report.review_error.is_some()
        || report
            .latest_review
            .as_ref()
            .map_or(report.review_round > 0, |review| {
                review.verdict != crate::coordinator::Verdict::Accept
            })
}

fn merge_under_consent(dir: &Path, consent: &serde_json::Value) -> Result<bool, String> {
    {
        let _lock = Lock::acquire(dir)?;
        let report = load(dir)?;
        if report.state != "waiting_approval"
            || dir.join("stop.request").exists()
            || dir
                .parent()
                .is_some_and(|p| p.join("phase-chain.stop").exists())
            || report.error.is_some()
            || automatic_review_blocked(&report)
            || report.tasks.iter().any(|t| {
                t.status != "completed"
                    || t.error.is_some()
                    || t.pending_tool.is_some()
                    || t.tool_request.is_some()
                    || t.restriction.is_some()
            })
        {
            if report.state == "waiting_approval" {
                let reason = if automatic_review_blocked(&report) {
                    crate::ui::messages::text("native.automatic_merge_paused_review")
                } else {
                    crate::ui::messages::text("native.automatic_merge_paused_gate")
                };
                record_phase_automation(dir, "paused", None, reason);
            }
            return Ok(false);
        }
        if consent["plan_digest"]
            != digest(&serde_json::to_vec(&report.plan).map_err(|e| e.to_string())?)
        {
            return Err("automatic merge consent no longer matches the executed plan".into());
        }
        let fingerprint = super::approval::binding(dir, &report)?;
        let candidate = report.candidate.as_ref().ok_or("no verified candidate")?;
        let mut store = Store::open(dir.join("state.sqlite"))?;
        store.record("approval",&serde_json::json!({"fingerprint":fingerprint,"candidate":candidate.commit,"automatic":true,"plan_digest":consent["plan_digest"]}),"Automatic approval of exact verified candidate under operator opt-in")?;
        let mut report = report;
        report.state = "approved".into();
        save(&mut store, dir, &report)?;
    }
    super::approval::merge(dir)?;
    Ok(true)
}

// Only reviewed automatic fallback call sites may carry an existing exact consent forward.
pub(super) fn carry_fallback_consent(
    dir: &Path,
    before: &Plan,
    after: &Plan,
    store: &mut Store,
) -> Result<(), String> {
    let consent: serde_json::Value = match fs::read(dir.with_extension("auto-merge.json")) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    let previous = digest(&serde_json::to_vec(before).map_err(|e| e.to_string())?);
    if consent["enabled"] != true || consent["plan_digest"] != previous {
        return Ok(());
    }
    set_auto_merge(dir, true, after)?;
    store.record("automatic_merge_fallback_consent", &serde_json::json!({"previous_plan_digest":previous,"plan_digest":digest(&serde_json::to_vec(after).map_err(|e|e.to_string())?),"reviewed_fallback":true}), "Automatic merge consent carried across an already reviewed fallback; all other gates remain")
}

/// Append an operator-visible event for a phased run. Audit errors do not undo a merge.
pub fn record_phase_automation(dir: &Path, step: &str, next: Option<&str>, reason: &str) {
    let Some(status) = phase_status(dir) else {
        return;
    };
    let phase = next
        .or_else(|| status["phase"].as_str())
        .unwrap_or_default();
    let reason: String = reason.chars().take(1024).collect();
    let event = serde_json::json!({"step":step,"phase":phase,"reason":reason,"at_ms":now() as u64});
    if let Err(error) = Store::open(dir.join("state.sqlite")).and_then(|mut store| {
        if store.document("phase_automation").is_ok_and(|previous| {
            previous["step"] == event["step"]
                && previous["phase"] == event["phase"]
                && previous["reason"] == event["reason"]
        }) {
            return Ok(());
        }
        store.record("phase_automation", &event, &reason)
    }) {
        eprintln!("Phase automation audit could not be persisted: {error}");
    }
}

pub fn record_phase_verification_stop(dir: &Path, report: &Report) {
    if !matches!(report.state.as_str(), "failed" | "blocked") {
        return;
    }
    let consent = fs::read(dir.with_extension("auto-merge.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    if consent.is_some_and(|consent| consent["enabled"] == true) {
        record_phase_automation(
            dir,
            "paused",
            None,
            report
                .review_error
                .as_deref()
                .or(report.error.as_deref())
                .unwrap_or("Verification requires operator action"),
        );
    }
}
