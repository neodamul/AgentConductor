use super::*;
use serde_json::json;

#[test]
fn escalation_requires_claude_full_access_and_a_human_decision() {
    let root = std::env::temp_dir().join(format!(
        "ac-denial-{}",
        crate::native_guard::session_id().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("owned.txt"), "fixture").unwrap();
    let spool = root.join("stdout.jsonl");
    let mut profile: AgentProfile = serde_json::from_value(json!({
        "id":"agent","parser":"claude","executable":"claude","args":[],"permission_mode":"full_access"
    })).unwrap();
    let event = json!({"type":"result","permission_denials":[{
        "tool_name":"Bash","tool_input":{"command":"curl https://example.invalid"}
    }]});
    fs::write(&spool, format!("not json\n{event}\n")).unwrap();
    let paths = vec!["owned.txt".to_string()];
    let found = request(&profile, &spool, &root, &paths).expect("a network call needs approval");
    assert_eq!(found.tool, "Bash");
    assert_eq!(found.input["command"], "curl https://example.invalid");
    assert_eq!(found.reason, DENIAL_REASON);

    profile.permission_mode = "read_only".into();
    assert!(request(&profile, &spool, &root, &paths).is_none());
    profile.permission_mode = "full_access".into();
    profile.parser = crate::protocol::Provider::Codex;
    assert!(request(&profile, &spool, &root, &paths).is_none());
    profile.parser = crate::protocol::Provider::Claude;
    for denial in [
        json!({}),
        json!({"tool_name":"Bash","tool_input":"not an object"}),
        json!({"tool_name":"Read","tool_input":{"file_path":"owned.txt"}}),
    ] {
        fs::write(
            &spool,
            format!(
                "{}\n",
                json!({"type":"result","permission_denials":[denial]})
            ),
        )
        .unwrap();
        assert!(request(&profile, &spool, &root, &paths).is_none());
    }
    fs::remove_dir_all(root).unwrap();
}
