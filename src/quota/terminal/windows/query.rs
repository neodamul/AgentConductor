use super::*;
fn collect(
    p: AgentProfile,
    dir: PathBuf,
    cwd: PathBuf,
    wait: Duration,
) -> Result<Snapshot, String> {
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let policy = crate::failure_policy::policy_for(&p);
    let mut s = Session::open(&p, &cwd, &dir)?;
    let mut owner = crate::process::Ownership {
        coordinator_pid: std::process::id(),
        pid: Some(s.pid),
        process_group: Some(s.pid as i32),
        process_created_at: crate::process::windows_job::creation_time(s.process.as_raw_handle()),
        phase: "running".into(),
        exit_code: None,
        termination_signal: None,
        stopped: false,
        timed_out: false,
    };
    crate::process::record_owner(&dir, &owner)?;
    let mut spool = File::create(dir.join("stdout.terminal")).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    let mut sent = false;
    let mut unread: Option<String> = None;
    let mut found = None;
    // Output before the last trust answer is not read again.
    let (mut start, mut answers) = (0, 0);
    let end = Instant::now() + wait;
    let (mut quiet, settle) = (0u64, super::super::settled_unreadable(wait));
    let result = (|| {
        loop {
            if Instant::now() >= end {
                owner.timed_out = true;
                return Err(super::super::quota_timeout(sent, wait, unread.as_deref()));
            }
            if s.overflow.load(Ordering::Acquire) {
                return Err(crate::ui::messages::text("failure.claude.queue_limit").into());
            }
            match s
                .receiver
                .as_ref()
                .unwrap()
                .recv_timeout(Duration::from_millis(1000))
            {
                Ok(chunk) => {
                    quiet = 0;
                    if data.len() + chunk.len() > 1024 * 1024 {
                        return Err(crate::ui::messages::text("failure.claude.output_limit").into());
                    }
                    spool.write_all(&chunk).map_err(|e| e.to_string())?;
                    data.extend(chunk);
                    let text = super::super::plain(&String::from_utf8_lossy(&data[start..]));
                    use crate::failure_policy::{Action, Kind};
                    let decision = super::super::screen_decision(policy.as_ref(), &text, answers);
                    if decision.action == Action::Block {
                        return Err(decision.detail(""));
                    }
                    if decision.kind == Kind::TrustPrompt && decision.action == Action::Retry {
                        s.input
                            .write_all(super::super::claude_trust_answer(&text))
                            .map_err(|e| e.to_string())?;
                        s.input.flush().map_err(|e| e.to_string())?;
                        answers += 1;
                        start = data.len();
                        continue;
                    }
                    if !sent && super::super::claude_usage_ready(&text) {
                        s.input.write_all(b"/usage\r").map_err(|e| e.to_string())?;
                        s.input.flush().map_err(|e| e.to_string())?;
                        sent = true;
                    }
                    if sent {
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map_err(|e| e.to_string())?
                            .as_secs() as i64;
                        match super::super::parse_claude_usage(&text, now) {
                            Ok(snapshot) => found = Some(snapshot),
                            Err(reason) => unread = Some(reason),
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) if found.is_some() => {
                    return Ok(found.take().unwrap());
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return found.ok_or(
                        crate::ui::messages::text("failure.claude.closed_before_quota").into(),
                    );
                }
                Err(_) => {
                    quiet += 1;
                    if sent
                        && Duration::from_secs(quiet) >= settle
                        && let Some(reason) = &unread
                    {
                        return Err(super::super::quota_unreadable(reason));
                    }
                }
            }
        }
    })();
    owner.exit_code = s.finish();
    owner.phase = "terminal".into();
    crate::process::record_owner(&dir, &owner)?;
    result
}
pub async fn query_claude_within(
    p: &AgentProfile,
    dir: &Path,
    cwd: &Path,
    wait: Duration,
) -> Result<Snapshot, String> {
    // An empty lpCurrentDirectory is not NULL: CreateProcessW fails with os error 123.
    super::super::require_project(cwd)?;
    let (p, dir, cwd) = (p.clone(), dir.to_owned(), cwd.to_owned());
    tokio::task::spawn_blocking(move || collect(p, dir, cwd, wait))
        .await
        .map_err(|_| crate::ui::messages::text("failure.claude.collector_failed").to_string())?
}
