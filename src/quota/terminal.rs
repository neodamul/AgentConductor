use super::Snapshot;

mod parse;
mod screens;
mod session_env;
#[cfg(target_os = "macos")]
use crate::failure_policy::Kind;
use crate::failure_policy::{Action, auth_status, policy_for};
pub use parse::parse_claude_usage;
#[cfg_attr(not(any(target_os = "macos", windows)), allow(unused_imports))]
use screens::plain;
pub use screens::{claude_trust_answer, claude_usage_ready};

/// GitHub #297 / #315: the whole Claude query (start, trust screen, prompt, `/usage` answer) is given up
/// after this long. A company PC with scanning, managed settings or a proxy needed more than 20 s and
/// then more than 60 s; a fast machine is unaffected because the query ends as soon as `/usage` is parsed.
/// Custom quota commands allow up to 300 s, so this stays inside that range.
pub const CLAUDE_WAIT: std::time::Duration = std::time::Duration::from_secs(180);

/// `unread` is the last reason a screen could not be parsed: a screen that was read but not
/// understood must not look like a CLI that never answered (GitHub #295).
fn quota_timeout(sent: bool, wait: std::time::Duration, unread: Option<&str>) -> String {
    use crate::ui::messages::{render, text};
    let stage = if sent {
        "failure.claude.usage_response"
    } else {
        "failure.claude.usage_prompt"
    };
    let unread = unread.map_or_else(String::new, |reason| {
        render("failure.claude.usage_read_error", &[("reason", reason)])
    });
    render(
        "failure.claude.usage_timeout",
        &[
            ("stage", text(stage)),
            ("seconds", &wait.as_secs().to_string()),
            ("unread", &unread),
        ],
    )
}

/// GitHub #568: a `/usage` screen that stays unreadable and silent is not waited for until the limit
/// (a signed-out CLI or one billed per API use shows no subscription windows); the screen is named at once.
const SETTLE_CAP_SECS: u64 = 20;

fn settled_unreadable(wait: std::time::Duration) -> std::time::Duration {
    (wait / 4).min(std::time::Duration::from_secs(SETTLE_CAP_SECS))
}

fn quota_unreadable(reason: &str) -> String {
    crate::ui::messages::render("failure.claude.usage_unreadable", &[("reason", reason)])
}

pub async fn query_claude(
    profile: &crate::plan::AgentProfile,
    dir: &std::path::Path,
    cwd: &std::path::Path,
) -> Result<Snapshot, String> {
    if let Some(message) = auth_blocker(profile).await {
        return Err(crate::ui::messages::text(message).into());
    }
    query_claude_within(profile, dir, cwd, CLAUDE_WAIT).await
}

/// GitHub #1079: a sub-second pre-flight; a failed, slow or unreadable status falls back to the screen check.
/// The status process tree is contained and reaped, so nothing it started outlives the query.
async fn auth_blocker(profile: &crate::plan::AgentProfile) -> Option<&'static str> {
    use tokio::io::AsyncReadExt;
    let executable = crate::executable::resolve(&profile.executable)
        .unwrap_or_else(|| profile.executable.clone().into());
    let mut command = tokio::process::Command::from(crate::subprocess::command(executable));
    for (name, _) in std::env::vars().filter(|(name, _)| session_env::is_session_marker(name)) {
        command.env_remove(name);
    }
    command
        .args(["auth", "status", "--json"])
        .envs(&profile.environment)
        .env_remove("ANTHROPIC_API_KEY")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    crate::process::ProcessGroup::prepare(&mut command);
    let Ok(mut child) = command.spawn() else {
        return None;
    };
    let Ok(group) = crate::process::ProcessGroup::adopt(&child) else {
        let _ = child.kill().await;
        return None;
    };
    let mut stdout = child.stdout.take();
    let read = async {
        let mut out = Vec::new();
        if let Some(pipe) = stdout.as_mut() {
            let _ = pipe.read_to_end(&mut out).await;
        }
        out
    };
    let out = tokio::time::timeout(std::time::Duration::from_secs(5), read).await;
    group.kill();
    let _ = child.wait().await;
    let result = auth_status(policy_for(profile).as_ref(), &out.ok()?)?;
    (result.action == Action::Block).then_some(result.message)
}
#[cfg(any(target_os = "macos", windows))]
fn screen_decision(
    policy: &dyn crate::failure_policy::FailurePolicy,
    text: &str,
    answers: u8,
) -> crate::failure_policy::Decision {
    let mut obs =
        crate::failure_policy::Observation::text(crate::failure_policy::Stage::Terminal, text, 0);
    obs.attempts.trust_answers = answers;
    policy.decide(&obs)
}

/// GitHub #679: the usage popup recognises this text and shows a hint instead of a failure.
pub(crate) const NO_PROJECT_FOLDER: &str = "failure.claude.no_project_folder";
/// Claude only answers /usage inside a project folder it already trusts.
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
fn require_project(cwd: &std::path::Path) -> Result<(), String> {
    if cwd.as_os_str().is_empty() {
        return Err(crate::ui::messages::text(NO_PROJECT_FOLDER).into());
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", windows)))]
pub async fn query_claude_within(
    _profile: &crate::plan::AgentProfile,
    _dir: &std::path::Path,
    _cwd: &std::path::Path,
    _wait: std::time::Duration,
) -> Result<Snapshot, String> {
    Err(crate::ui::messages::text("failure.claude.unsupported_terminal").into())
}

#[cfg(target_os = "macos")]
pub async fn query_claude_within(
    profile: &crate::plan::AgentProfile,
    dir: &std::path::Path,
    cwd: &std::path::Path,
    wait: std::time::Duration,
) -> Result<Snapshot, String> {
    use std::os::unix::fs::PermissionsExt;
    use std::{
        process::Stdio,
        time::{Duration, SystemTime, UNIX_EPOCH},
    };
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        process::Command,
    };
    require_project(cwd)?;
    let policy = policy_for(profile);
    tokio::fs::create_dir(dir)
        .await
        .map_err(|e| e.to_string())?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
        .map_err(|e| e.to_string())?;
    let stderr = std::fs::File::create(dir.join("stderr.log")).map_err(|e| e.to_string())?;
    // GitHub #696: `script` looks the program up in the app's PATH, which is minimal when the app is opened from
    // Finder; the executable is resolved here with the known install folders instead.
    let executable = crate::executable::resolve(&profile.executable)
        .unwrap_or_else(|| profile.executable.clone().into());
    let mut command = Command::new("/usr/bin/script");
    for (name, _) in std::env::vars().filter(|(name, _)| session_env::is_session_marker(name)) {
        command.env_remove(name);
    }
    command
        .args([
            "-q",
            "/dev/null",
            &executable.to_string_lossy(),
            "--ax-screen-reader",
            "--tools",
            "",
            "--strict-mcp-config",
            "--setting-sources",
            "",
            "--settings",
            "{\"disableAllHooks\":true}",
        ])
        .envs(&profile.environment)
        .env_remove("ANTHROPIC_API_KEY")
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr)
        .kill_on_drop(true);
    crate::process::ProcessGroup::prepare(&mut command);
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let pid = child
        .id()
        .ok_or(crate::ui::messages::text("failure.claude.missing_pid"))?;
    let group = crate::process::ProcessGroup::adopt(&child)?;
    let mut owner = crate::process::Ownership {
        coordinator_pid: std::process::id(),
        pid: Some(pid),
        process_group: Some(pid as i32),
        process_created_at: None,
        phase: "running".into(),
        exit_code: None,
        termination_signal: None,
        stopped: false,
        timed_out: false,
    };
    crate::process::record_owner(dir, &owner)?;
    let mut input = child
        .stdin
        .take()
        .ok_or(crate::ui::messages::text("failure.claude.missing_stdin"))?;
    let mut output = child
        .stdout
        .take()
        .ok_or(crate::ui::messages::text("failure.claude.missing_stdout"))?;
    let mut spool = tokio::fs::File::create(dir.join("stdout.terminal"))
        .await
        .map_err(|e| e.to_string())?;
    let mut sent = false;
    let mut unread: Option<String> = None;
    let collect = async {
        let mut data = Vec::new();
        let mut found = None;
        // Output before the last trust answer is not read again.
        let (mut start, mut answers) = (0, 0);
        let (mut quiet, settle) = (0u64, settled_unreadable(wait));
        loop {
            let mut buffer = [0; 8192];
            let count = match tokio::time::timeout(Duration::from_secs(1), output.read(&mut buffer))
                .await
            {
                Ok(n) => {
                    quiet = 0;
                    n.map_err(|e| e.to_string())?
                }
                Err(_) if found.is_some() => {
                    return found.ok_or_else(|| "quota missing".to_string());
                }
                Err(_) => {
                    quiet += 1;
                    if sent
                        && Duration::from_secs(quiet) >= settle
                        && let Some(reason) = &unread
                    {
                        return Err(quota_unreadable(reason));
                    }
                    continue;
                }
            };
            if count == 0 {
                return found.ok_or_else(|| {
                    crate::ui::messages::text("failure.claude.closed_before_quota").to_string()
                });
            }
            data.extend_from_slice(&buffer[..count]);
            if data.len() > 1024 * 1024 {
                return Err(crate::ui::messages::text("failure.claude.output_limit").into());
            }
            spool
                .write_all(&buffer[..count])
                .await
                .map_err(|e| e.to_string())?;
            let text = plain(&String::from_utf8_lossy(&data[start..]));
            let decision = screen_decision(policy.as_ref(), &text, answers);
            if decision.action == Action::Block {
                return Err(decision.detail(""));
            }
            if decision.kind == Kind::TrustPrompt && decision.action == Action::Retry {
                input
                    .write_all(claude_trust_answer(&text))
                    .await
                    .map_err(|e| e.to_string())?;
                input.flush().await.map_err(|e| e.to_string())?;
                answers += 1;
                start = data.len();
                continue;
            }
            if !sent && claude_usage_ready(&text) {
                input
                    .write_all(b"/usage\r")
                    .await
                    .map_err(|e| e.to_string())?;
                input.flush().await.map_err(|e| e.to_string())?;
                sent = true;
            }
            if sent {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|e| e.to_string())?
                    .as_secs() as i64;
                match parse_claude_usage(&text, now) {
                    Ok(snapshot) => found = Some(snapshot),
                    Err(reason) => unread = Some(reason),
                }
            }
        }
    };
    let result = tokio::time::timeout(wait, collect).await;
    owner.timed_out = result.is_err();
    let result = result
        .map_err(|_| quota_timeout(sent, wait, unread.as_deref()))
        .and_then(|r| r);
    drop(input);
    drop(group);
    let status = tokio::time::timeout(Duration::from_secs(3), child.wait())
        .await
        .map_err(|_| "quota process reap timed out")?
        .map_err(|e| e.to_string())?;
    owner.phase = "terminal".into();
    owner.exit_code = status.code();
    owner.termination_signal = crate::process::exit_signal(&status);
    crate::process::record_owner(dir, &owner)?;
    result
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::query_claude_within;
