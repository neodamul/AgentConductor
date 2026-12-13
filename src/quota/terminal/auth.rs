use super::*;
/// GitHub #1079: a sub-second pre-flight; a failed, slow or unreadable status falls back to the screen check.
/// The status process tree is contained and reaped, so nothing it started outlives the query.
pub(super) async fn auth_blocker(profile: &crate::plan::AgentProfile) -> Option<&'static str> {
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
