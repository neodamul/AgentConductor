#![cfg(unix)]
use agentconductor::{
    gates::{Context, Ledger, ToolRequest},
    messenger::{self, Kind, Settings, inbound},
};
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn rejected_decision_is_audited_as_ignored_and_not_applied_twice() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    let workspace = root.join("workspace");
    let run = root.join("run");
    fs::create_dir_all(&workspace).unwrap();
    fs::create_dir(&run).unwrap();
    messenger::save_secret(&workspace, Some("https://hooks.example.test/test")).unwrap();
    messenger::save_secret_value(&workspace, Some("token"), Some("fixture-token")).unwrap();
    let mut ledger = Ledger::open(&run.join("state.sqlite")).unwrap();
    let context = Context {
        epoch: 1,
        task: "build".into(),
        session: "fixture".into(),
        workspace: "fixture".into(),
        plan_sha256: "plan".into(),
        workspace_sha256: "workspace".into(),
    };
    let request = ToolRequest {
        tool: "Bash".into(),
        input: serde_json::json!({"command":"test"}),
        reason: "Fixture".into(),
    };
    let id = ledger.request(&context, &request, 1).unwrap();
    drop(ledger);
    let curl = root.join("curl");
    let response = serde_json::json!({"ok":true,"messages":[
        {"user":"U1","text":format!("allow {}", inbound::code(&id)),"ts":"10.1"}
    ]})
    .to_string();
    let response_file = root.join("response.json");
    fs::write(&response_file, response).unwrap();
    fs::write(&curl, format!("#!/bin/sh\ninput=$(cat)\ncase \"$input\" in *conversations.history*) cat '{}';; esac\n", response_file.display())).unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    // SAFETY: this test is the only test in this process, so no other thread reads the environment.
    unsafe { std::env::set_var("AGENTCONDUCTOR_MESSENGER_CURL", &curl) };
    let settings = Settings {
        enabled: true,
        decisions: true,
        kind: Kind::Slack,
        slack_channel: Some("C1".into()),
        approvers: vec!["U1".into()],
        ..Default::default()
    };
    messenger::link_run(&run, &workspace, "Team", "Goal", &settings).unwrap();
    let mut attempts = 0;
    let mut apply = |_: &str, _: bool| {
        attempts += 1;
        Err("request changed after review".to_string())
    };
    let first = inbound::poll_once(&run, &mut apply).unwrap();
    assert_eq!(first.announced, 1);
    assert!(first.applied.is_empty());
    assert!(
        first
            .ignored
            .iter()
            .any(|reason| reason.contains("changed after review"))
    );
    let again = inbound::poll_once(&run, &mut apply).unwrap();
    assert_eq!(again.announced, 0);
    assert!(again.applied.is_empty());
    assert_eq!(attempts, 1);
    let ledger = Ledger::open(&run.join("state.sqlite")).unwrap();
    assert_eq!(ledger.requests().unwrap()[0].status, "pending");
    drop(ledger);
    // SAFETY: as above, no other thread reads the environment.
    unsafe { std::env::remove_var("AGENTCONDUCTOR_MESSENGER_CURL") };
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn decision_parser_requires_a_leading_command_and_exact_hex_code() {
    for value in [
        "please allow 12345678",
        "allow 1234567",
        "allow 123456789",
        "allow 1234567g",
        "allow",
        "@agent reject zzzzzzzz",
        "maybe 12345678",
    ] {
        assert_eq!(inbound::parse(value), None, "{value}");
    }
    assert_eq!(
        inbound::parse("@agent <@U1> APPROVE 1a2b3c4d"),
        Some((true, "1A2B3C4D".into()))
    );
    assert_eq!(
        inbound::parse("reject (ABCDEF01)"),
        Some((false, "ABCDEF01".into()))
    );
}
