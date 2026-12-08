#![cfg(unix)]
//! GitHub #1235: a coordinator that prints its answer and then hangs is stopped and its answer kept.
use agentconductor::{coordinator, plan::AgentProfile};
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

fn script(root: &std::path::Path, body: &str) -> AgentProfile {
    std::fs::create_dir_all(root).unwrap();
    let path = root.join("coordinator.sh");
    std::fs::write(&path, format!("#!/bin/sh\ncat > /dev/null\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    serde_json::from_value(serde_json::json!({"id":"coordinator","executable":path,"args":[],"parser":"claude","permission_mode":"read_only"})).unwrap()
}

async fn ask(
    root: &std::path::Path,
    profile: &AgentProfile,
    timeout: u64,
) -> Result<serde_json::Value, String> {
    std::fs::create_dir_all(root.join("project")).unwrap();
    coordinator::run_json_within(
        profile,
        &root.join("project"),
        &root.join("run"),
        "# Document\n\nx\n\n# Task\n\ny\n\n# Format\n\nReturn {\"answer\": \"text\"}.\n",
        "answer",
        None,
        Duration::from_secs(timeout),
    )
    .await
}

#[tokio::test]
async fn an_answer_printed_before_a_hang_is_used_instead_of_a_timeout() {
    let root = std::env::temp_dir().join(format!("ac-late-exit-{}", std::process::id()));
    let profile = script(
        &root,
        r#"echo '{"type":"result","is_error":false,"result":"{\"answer\":\"kept\"}"}'
sleep 60"#,
    );
    let began = Instant::now();
    let value = ask(&root, &profile, 40).await.unwrap();
    assert_eq!(value["answer"], "kept");
    assert!(
        began.elapsed() < Duration::from_secs(30),
        "stopped after the grace, not at the timeout"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn a_failure_excerpt_never_starts_inside_a_character() {
    let root = std::env::temp_dir().join(format!("ac-late-exit-utf8-{}", std::process::id()));
    // 2000 three-byte characters and one byte after them: a 1500-byte tail starts mid-character.
    let profile = script(
        &root,
        "printf 'x'; i=0; while [ $i -lt 2000 ]; do printf '한'; i=$((i+1)); done; printf 'z'; exit 3",
    );
    let error = ask(&root, &profile, 20).await.unwrap_err();
    assert!(!error.contains('\u{FFFD}'), "{error}");
    assert!(error.contains("한한"), "{error}");
    std::fs::remove_dir_all(root).unwrap();
}
