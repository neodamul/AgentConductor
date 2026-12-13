use super::*;
pub(super) async fn wait_for_retry(report: &Report, dir: &Path) -> bool {
    if let Some(retry_at) = report
        .tasks
        .iter()
        .filter(|task| task.status == "pending" && task.timeouts > 0)
        .map(|task| task.retry_not_before)
        .filter(|retry_at| *retry_at > (now() / 1000) as i64)
        .min()
    {
        let delay = retry_at.saturating_sub((now() / 1000) as i64).max(0) as u64;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(delay);
        while !dir.join("stop.request").exists() {
            tokio::select! {
                _ = tokio::time::sleep_until(deadline) => break,
                _ = tokio::time::sleep(Duration::from_millis(100)) => {}
            }
        }
        return true;
    }
    false
}

pub(super) fn schedule(
    report: &mut Report,
    i: usize,
    timeout: u64,
    store: &mut Store,
) -> Result<(), String> {
    let task = &mut report.tasks[i];
    task.status = "pending".into();
    task.retry_not_before = (now() / 1000) as i64 + timeout.min(60) as i64;
    report.error = task.error.clone();
    store.record(
        "task_timeout_resume",
        &serde_json::json!({
            "task": task.id, "attempt": task.attempt, "timeouts": task.timeouts,
            "retry_at": task.retry_not_before, "evidence": task.artifacts
        }),
        "Task reached its wall-time limit; retained partial work and scheduled automatic resume",
    )
}
