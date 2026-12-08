//! GitHub #1230: after the CLI refuses full access, the operator may switch the run's Claude agent to native_callback.
use super::*;

/// DD-131: never a silent change; only this explicit operator action rewrites the pinned profile of a stopped run.
pub fn use_native_callback(dir: &Path, agent: &str) -> Result<(), String> {
    let _lock = Lock::acquire(dir)?;
    let mut report = load(dir)?;
    editable(&report)?;
    let profile = report
        .plan
        .agents
        .iter_mut()
        .find(|a| a.id == agent)
        .ok_or("unknown agent")?;
    let full = crate::adapters::full_access_args(crate::protocol::Provider::Claude);
    if profile.parser != crate::protocol::Provider::Claude
        || profile.permission_mode != "full_access"
        || full.as_ref() != Some(&profile.args)
    {
        return Err(
            "only a Claude agent on the full-access template switches to native_callback".into(),
        );
    }
    profile.args =
        crate::adapters::invocation(crate::protocol::Provider::Claude, None, "{task_file}")?.args;
    profile.permission_mode = "native_callback".into();
    crate::native_guard::validate(profile)?;
    // The guarded callback opens its own session; a session the refused run reported is not resumed.
    for (task, planned) in report.tasks.iter_mut().zip(&report.plan.tasks) {
        if planned.agent == agent && task.status != "completed" {
            task.session_id = None;
            task.session_established = false;
        }
    }
    report.plan.validate()?;
    let mut store = Store::open(dir.join("state.sqlite"))?;
    store.record(
        "permission_mode",
        &serde_json::json!({"agent":agent,"from":"full_access","to":"native_callback"}),
        "Human switched the agent to native_callback after the CLI refused full access",
    )?;
    save(&mut store, dir, &report)
}
