use super::*;
use crate::protocol::Provider;

#[test]
fn disable_tools_only_for_the_verified_claude_template() {
    let template = adapters::invocation(Provider::Claude, None, "unused").unwrap();
    let profile: AgentProfile = serde_json::from_value(serde_json::json!({
        "id":"claude", "executable":"claude", "parser":"claude", "args":template.args,
        "permission_mode":"native_callback"
    }))
    .unwrap();
    let tool_list =
        |args: Vec<String>| args.windows(2).find(|pair| pair[0] == "--tools").unwrap()[1].clone();
    assert_eq!(
        tool_list(read_only_args(&profile, "input").unwrap()),
        "Read,Grep,Glob"
    );
    assert_eq!(
        tool_list(args::read_only_args_with_tools(&profile, "input", "").unwrap()),
        ""
    );

    let custom: AgentProfile = serde_json::from_value(serde_json::json!({
        "id":"custom", "executable":"local-cli", "parser":"custom",
        "args":["--regular"], "read_only_args":["--query"], "permission_mode":"read_only"
    }))
    .unwrap();
    assert_eq!(
        args::read_only_args_with_tools(&custom, "input", "").unwrap(),
        ["--query"]
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_silent_timeout_retries_once_within_the_budget_and_preserves_logs() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!(
        "ac-optimizer-timeout-{}",
        crate::native_guard::session_id().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let script = root.join("mock.sh");
    fs::write(
        &script,
        r#"#!/bin/sh
prompt=$(cat)
case "$prompt" in
  *"Always timeout"*) sleep 30 ;;
  *"Previous attempt timed out."*)
    printf '%s\n' '{"type":"result","payload":{"optimized":"Rewritten"}}' ;;
  *) sleep 30 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let profile: AgentProfile = serde_json::from_value(serde_json::json!({
        "id":"mock", "executable":script, "parser":"custom", "args":[],
        "permission_mode":"read_only"
    }))
    .unwrap();
    let dir = root.join("run");
    let prompt =
        crate::prompt_optimizer::build_prompt("Rewrite this [Jira:DEMO-1]", "English").unwrap();
    let exhausted_dir = root.join("exhausted");
    let exhausted_prompt =
        crate::prompt_optimizer::build_prompt("Always timeout", "English").unwrap();
    let budget = Duration::from_secs(4);
    let (value, exhausted) = tokio::join!(
        run_goal_rewrite(&profile, &root, &dir, &prompt, budget),
        run_goal_rewrite(&profile, &root, &exhausted_dir, &exhausted_prompt, budget),
    );
    assert!(exhausted.unwrap_err().contains("timed out"));
    for attempt in ["process-timeout-1", "process"] {
        let owner: crate::process::Ownership = serde_json::from_slice(
            &fs::read(exhausted_dir.join(attempt).join("owner.json")).unwrap(),
        )
        .unwrap();
        assert!(owner.timed_out);
    }
    assert!(!exhausted_dir.join("process-timeout-2").exists());
    let value = value.unwrap();
    assert_eq!(value["optimized"], "Rewritten");
    let retried = fs::read_to_string(dir.join("prompt.txt")).unwrap();
    assert!(retried.contains("[Jira:DEMO-1]"));
    assert!(retried.contains("Previous attempt timed out."));
    assert!(dir.join("process-timeout-1/owner.json").is_file());
    assert!(dir.join("process/owner.json").is_file());
    assert!(!dir.join("process-timeout-2").exists());
    fs::remove_dir_all(root).unwrap();
}
