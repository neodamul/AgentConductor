use super::*;

pub(super) fn binding(dir: &Path, report: &Report) -> Result<String, String> {
    if let Some(source) = &report.folder {
        source.validate()?;
    }
    let git = Repository::open(&report.repo)?;
    if git.head()? != report.base || git.branch()? != report.branch {
        return Err("target branch changed since verification".into());
    }
    let candidate = report.candidate.as_ref().ok_or("no verified candidate")?;
    if let Some(source) = &report.folder {
        for path in &candidate.changed {
            source.safe_path(path)?;
        }
    }
    if report.plan.workspace_mode == WorkspaceMode::Shared
        && !git
            .command(&["diff", "--cached", "--name-only"])?
            .is_empty()
    {
        return Err("shared Git index changed since verification".into());
    }
    if digest(&git.diff(&report.base, &candidate.commit)?)
        != report.diff_hash.clone().ok_or("missing diff hash")?
    {
        return Err("candidate Git diff differs from verified evidence".into());
    }
    if git.text(&["rev-parse", &format!("{}^{{tree}}", candidate.commit)])? != candidate.tree {
        return Err("candidate tree identity mismatch".into());
    }
    if file_digest(&dir.join("diff.patch"))?
        != report.diff_hash.clone().ok_or("diff evidence missing")?
    {
        return Err("diff evidence changed".into());
    }
    for test in &report.tests {
        if !report.test_passed(test)
            || file_digest(&test.stdout)? != test.stdout_hash
            || file_digest(&test.stderr)? != test.stderr_hash
        {
            return Err("test evidence changed or failed".into());
        }
    }
    if report.tests.len() != report.plan.tasks.len() {
        return Err("integration tests incomplete".into());
    }
    let verification = Repository::open(&report.verification_cwd)?;
    if report.plan.workspace_mode == WorkspaceMode::Worktree {
        git.clean()?;
    }
    let base = if report.plan.workspace_mode == WorkspaceMode::Worktree {
        &candidate.commit
    } else {
        &report.base
    };
    if verification
        .snapshot(base, &scopes(&report.plan), &dir.join("approval.index"))?
        .tree
        != candidate.tree
    {
        return Err("candidate files changed since verification".into());
    }
    let value = serde_json::json!({"repo":report.repo,"base":report.base,"branch":report.branch,"candidate":candidate,"plan":report.plan,"diff_hash":report.diff_hash,"tests":report.tests,"folder":report.folder});
    Ok(digest(
        &serde_json::to_vec(&value).map_err(|e| e.to_string())?,
    ))
}

/// GitHub #1170: a file outside the owned paths that appeared after verification (for example an agent CLI's config)
/// fails the run with the out-of-scope error, so the Room shows the paths and the scope recovery instead of offering
/// the same approval again.
fn refuse_out_of_scope(
    dir: &Path,
    report: &mut Report,
    bound: Result<String, String>,
) -> Result<String, String> {
    let Err(error) = bound else { return bound };
    if error.starts_with("out-of-scope change:") {
        report.state = "failed".into();
        report.error = Some(error.clone());
        let mut store = Store::open(dir.join("state.sqlite"))?;
        store.record(
            "approval",
            &serde_json::Value::Null,
            "Approval refused: a change outside the owned paths appeared after verification",
        )?;
        save(&mut store, dir, report)?;
    }
    Err(error)
}
pub fn approve(dir: &Path, candidate: &str) -> Result<(), String> {
    let _lock = Lock::acquire(dir)?;
    let mut report = load(dir)?;
    if report.state != "waiting_approval" {
        return Err("run is not waiting for approval".into());
    }
    if report.candidate.as_ref().map(|c| c.commit.as_str()) != Some(candidate) {
        return Err("approval requires the exact candidate SHA".into());
    }
    let _repository_lease = crate::leases::WorkspaceLease::acquire(&report.repo, dir)?;
    let bound = binding(dir, &report);
    let fingerprint = refuse_out_of_scope(dir, &mut report, bound)?;
    let mut store = Store::open(dir.join("state.sqlite"))?;
    store.record(
        "approval",
        &serde_json::json!({"fingerprint":fingerprint,"candidate":candidate}),
        "Human approved exact integration candidate",
    )?;
    report.state = "approved".into();
    save(&mut store, dir, &report)
}
pub fn reject(dir: &Path, reason: &str) -> Result<(), String> {
    let _lock = Lock::acquire(dir)?;
    let mut report = load(dir)?;
    if !matches!(report.state.as_str(), "waiting_approval" | "approved") {
        return Err("run has no pending approval".into());
    }
    let git = Repository::open(&report.repo)?;
    let _repository_lease = crate::leases::WorkspaceLease::acquire(&report.repo, dir)?;
    crate::folder::restore_rejected(&git, &report, dir)?;
    report.state = "rejected".into();
    report.error = Some(reason.into());
    let mut store = Store::open(dir.join("state.sqlite"))?;
    store.record(
        "approval",
        &serde_json::Value::Null,
        "Human rejected candidate",
    )?;
    save(&mut store, dir, &report)?;
    release_worktrees(&git, dir, &mut store);
    Ok(())
}

/// #143: the run is final, so its linked checkouts go; the evidence stays in the run folder.
fn release_worktrees(git: &Repository, dir: &Path, store: &mut Store) {
    if let Err(error) = git.remove_worktrees_under(dir) {
        let _ = store.record(
            "worktree_cleanup",
            &serde_json::json!({"error":error}),
            "Linked worktrees of the finished run could not be removed",
        );
    }
}
/// Best effort: removes the linked worktrees of the run in `dir`, which is about to be deleted
/// or archived, so the repository keeps no entry pointing into it.
pub fn release_run_worktrees(dir: &Path) {
    if let Ok(report) = load(dir)
        && let Ok(git) = Repository::open(&report.repo)
    {
        let _ = git.remove_worktrees_under(dir);
    }
}
pub fn merge(dir: &Path) -> Result<(), String> {
    let _lock = Lock::acquire(dir)?;
    let mut report = load(dir)?;
    let _repository_lease = crate::leases::WorkspaceLease::acquire(&report.repo, dir)?;
    if report.state != "approved" {
        return Err("human approval is required before merge".into());
    }
    let mut store = Store::open(dir.join("state.sqlite"))?;
    let approval = store.document("approval")?;
    if dir.join("stop.request").exists()
        || (approval["automatic"] == true
            && dir
                .parent()
                .is_some_and(|p| p.join("phase-chain.stop").exists()))
    {
        return Err("Stop revoked merge approval".into());
    }
    let bound = binding(dir, &report);
    let fingerprint = refuse_out_of_scope(dir, &mut report, bound)?;
    if approval["fingerprint"] != fingerprint {
        return Err("approval no longer matches candidate and evidence".into());
    }
    let git = Repository::open(&report.repo)?;
    let candidate = &report.candidate.as_ref().unwrap().commit;
    if let Some(source) = &report.folder {
        let _source_lease = crate::leases::WorkspaceLease::acquire(&source.original, dir)?;
        source.apply(&git, report.candidate.as_ref().unwrap(), dir)?;
    } else {
        match report.plan.workspace_mode {
            WorkspaceMode::Shared => git.merge_shared(&report.branch, &report.base, candidate)?,
            WorkspaceMode::Worktree => {
                git.command(&["merge", "--ff-only", candidate])?;
            }
        }
    }
    report.state = "completed".into();
    save(&mut store, dir, &report)?;
    if let Some(source) = &report.folder {
        let mut working = report
            .tasks
            .iter()
            .map(|t| t.cwd.clone())
            .collect::<Vec<_>>();
        working.push(report.verification_cwd.clone());
        if let Err(error) = source.compact(dir, &working) {
            report.error = Some(format!(
                "Changes applied; private cleanup incomplete: {error}"
            ));
            save(&mut store, dir, &report)?;
        }
    }
    release_worktrees(&git, dir, &mut store);
    mark_completed_sessions(&report);
    // DD-62: the merge is final; a failed tree update is reported, not rolled back.
    sync_phase(dir).map_err(|e| format!("merged, but the slug tree update failed: {e}"))
}
