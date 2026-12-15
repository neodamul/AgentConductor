//! DD-179: plan amendments proposed by the coordinator. A deterministic validator decides what
//! may be applied; every amendment is an audit record with the values it replaced.
use super::*;
use serde_json::{Value, json};

/// Applied amendments allowed per run before a person decides.
pub const BUDGET: usize = 5;

pub(super) struct Prepared {
    amended: super::guardrail::Amended,
    drift: usize,
}

pub(super) struct Refusal {
    pub revision: usize,
    pub reason: String,
    pub retryable: bool,
}

fn applied_count(store: &Store) -> Result<usize, String> {
    Ok(store
        .audit("amendment", 1000)?
        .iter()
        .filter(|r| r["status"] == "applied")
        .count())
}

fn identity(task: &str, changes: &[Value], store: &Store) -> Result<String, String> {
    let seq = store.audit("amendment", 1000)?.len();
    Ok(format!(
        "am-{}",
        &digest(format!("{task}{changes:?}{seq}{}", now()).as_bytes())[..12]
    ))
}

/// Validate the complete proposal against a draft so a refusal leaves every task unchanged.
pub(super) fn prepare(
    report: &Report,
    store: &Store,
    proposal: &crate::coordinator::ReviewProposal,
) -> Result<Result<Vec<Option<Prepared>>, Refusal>, String> {
    let mut count = applied_count(store)?;
    let charter = store.optional_document("charter")?;
    let mut draft = report.plan.clone();
    let mut prepared = Vec::with_capacity(proposal.revisions.len());
    for (revision, change) in proposal.revisions.iter().enumerate() {
        if change.add_paths.is_empty() && change.add_dependencies.is_empty() {
            prepared.push(None);
            continue;
        }
        let refuse = |reason, retryable| {
            Ok(Err(Refusal {
                revision,
                reason,
                retryable,
            }))
        };
        if count >= BUDGET {
            return refuse(
                format!("the amendment budget of {BUDGET} per run is used up"),
                false,
            );
        }
        let index = task_index(report, &change.task)?;
        let amended = match super::guardrail::amend(
            &draft,
            index,
            &change.add_paths,
            &change.add_dependencies,
        ) {
            Ok(amended) => amended,
            Err(reason) => return refuse(format!("refused by the plan rules: {reason}"), true),
        };
        if let Some(risk) = amended.risk {
            return refuse(risk, false);
        }
        let drift = charter
            .as_ref()
            .map_or(0, |charter| super::guardrail::drift(charter, &amended.plan));
        if drift > super::guardrail::DRIFT_LIMIT {
            return refuse(
                format!(
                    "goal_drift: the task scopes would grow by {drift} paths beyond the charter (limit {})",
                    super::guardrail::DRIFT_LIMIT
                ),
                false,
            );
        }
        draft.clone_from(&amended.plan);
        count += 1;
        prepared.push(Some(Prepared { amended, drift }));
    }
    Ok(Ok(prepared))
}

pub(super) fn record_refusal(
    store: &mut Store,
    change: &crate::coordinator::Revision,
    reason: &str,
    retry: bool,
) -> Result<(), String> {
    let task = &change.task;
    let proposed = json!({"add_paths":change.add_paths,"add_dependencies":change.add_dependencies});
    let id = identity(task, std::slice::from_ref(&proposed), store)?;
    let (status, detail) = if retry {
        (
            "refused",
            format!("Amendment for task {task} was refused; request one correction"),
        )
    } else {
        (
            "escalated",
            format!("Amendment for task {task} needs a person: {reason}"),
        )
    };
    store.record(
        "amendment",
        &json!({"id":id,"status":status,"task":task,"proposed":proposed,"reason":reason}),
        &detail,
    )?;
    Ok(())
}

pub(super) fn apply(
    report: &mut Report,
    store: &mut Store,
    index: usize,
    revision: &crate::coordinator::Revision,
    prepared: Prepared,
) -> Result<(), String> {
    let Prepared { amended, drift } = prepared;
    let task = &revision.task;
    let previous = json!({"paths":report.plan.tasks[index].paths,"depends_on":report.plan.tasks[index].depends_on});
    let id = identity(task, &amended.changes, store)?;
    // Each prepared plan contains earlier scope changes, not earlier test-command revisions.
    report.plan.tasks[index].paths = amended.plan.tasks[index].paths.clone();
    report.plan.tasks[index].depends_on = amended.plan.tasks[index].depends_on.clone();
    store.record(
        "amendment",
        &json!({"id":id,"status":"applied","task":task,"changes":amended.changes,"previous":previous,"reason":revision.feedback,"drift":{"paths_added":drift,"limit":super::guardrail::DRIFT_LIMIT}}),
        &format!("Coordinator amended task {task}: {} (undo restores the earlier plan)", revision.feedback),
    )?;
    Ok(())
}

/// Restores what an applied amendment replaced. The run is left stopped so the operator
/// resumes explicitly; approvals are revoked.
pub fn amendment_undo(dir: &Path, id: &str) -> Result<(), String> {
    let _lock = Lock::acquire(dir)?;
    let mut report = load(dir)?;
    editable(&report)?;
    let mut store = Store::open(dir.join("state.sqlite"))?;
    let records = store.audit("amendment", 1000)?;
    if records
        .iter()
        .any(|r| r["id"] == id && r["status"] == "undone")
    {
        return Err("this amendment was already undone".into());
    }
    let applied = records
        .iter()
        .rev()
        .find(|r| r["id"] == id && r["status"] == "applied")
        .ok_or("no applied amendment has this id")?;
    let task = applied["task"].as_str().unwrap_or_default().to_owned();
    let index = task_index(&report, &task)?;
    report.plan.tasks[index].paths =
        serde_json::from_value(applied["previous"]["paths"].clone()).map_err(|e| e.to_string())?;
    report.plan.tasks[index].depends_on =
        serde_json::from_value(applied["previous"]["depends_on"].clone())
            .map_err(|e| e.to_string())?;
    report.plan.validate()?;
    invalidate(&mut report, index, &mut store)?;
    report.state = "stopped".into();
    store.record(
        "amendment",
        &json!({"id":id,"status":"undone","task":task,"changes":applied["changes"],"previous":applied["previous"]}),
        &format!("Operator undid the amendment of task {task}; the earlier plan is restored"),
    )?;
    save(&mut store, dir, &report)
}
