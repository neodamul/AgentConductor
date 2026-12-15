use super::super::*;

pub(super) fn bundle(
    dir: &Path,
    report: &Report,
) -> Result<(serde_json::Value, Vec<String>), String> {
    let mut evidence_ids = vec![];
    let mut tasks = vec![];
    for (i, task) in report.tasks.iter().enumerate() {
        evidence_ids.push(format!("agent:{}", task.id));
        let logs = task.artifacts.join("process");
        let stdout = logs.join("stdout.jsonl");
        let stderr = logs.join("stderr.log");
        tasks.push(serde_json::json!({"evidence_id":format!("agent:{}",task.id),"task":task.id,"status":task.status,"paths":report.plan.tasks[i].paths,"attempt":task.attempt,"error":task.error,
            "stdout":if stdout.exists(){evidence_excerpt(&stdout,4096)?}else{serde_json::Value::Null},
            "stderr":if stderr.exists(){evidence_excerpt(&stderr,4096)?}else{serde_json::Value::Null}}));
    }
    let mut tests = vec![];
    for test in &report.tests {
        if file_digest(&test.stdout)? != test.stdout_hash
            || file_digest(&test.stderr)? != test.stderr_hash
        {
            return Err("test evidence changed before coordinator review".into());
        }
        let id = format!("test:{}", test.task);
        evidence_ids.push(id.clone());
        let zero_exit_red = pending_red_review(report) && report.zero_exit_red(test);
        let mut evidence = serde_json::json!({
            "evidence_id": id,
            "passed": report.test_passed(test),
            "exit_code": test.exit_code,
            "timed_out": test.timed_out,
            "stdout": log_excerpt(&test.stdout, 4096, zero_exit_red)?,
            "stderr": log_excerpt(&test.stderr, 4096, zero_exit_red)?,
        });
        if zero_exit_red {
            evidence["zero_exit_red"] = true.into();
            evidence["test_command"] = serde_json::json!(
                report
                    .plan
                    .tasks
                    .iter()
                    .find(|task| task.id == test.task)
                    .map(|task| &task.test_command)
            );
        }
        tests.push(evidence);
    }
    let diff = if let Some(hash) = &report.diff_hash {
        let path = dir.join("diff.patch");
        if file_digest(&path)? != *hash {
            return Err("diff evidence changed before coordinator review".into());
        }
        evidence_ids.push("diff:combined".into());
        evidence_excerpt(&path, 16 * 1024)?
    } else {
        serde_json::Value::Null
    };
    let charter = Store::open(dir.join("state.sqlite"))?
        .optional_document("charter")?
        .unwrap_or(serde_json::Value::Null);
    let bundle = serde_json::json!({"charter":charter,"run_error":report.error,"base":report.base,"candidate":report.candidate,"tasks":tasks,"tests":tests,"diff":diff,"evidence_ids":evidence_ids});
    Ok((bundle, evidence_ids))
}
