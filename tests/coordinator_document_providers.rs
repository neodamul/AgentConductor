use agentconductor::{coordinator::read_document, protocol::Provider};
use serde_json::{Value, json};
use std::fs;

fn read(provider: Provider, events: &[Value]) -> Result<Value, String> {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    let path = root.join("events.jsonl");
    fs::write(
        &path,
        events
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap();
    let result = read_document(provider, &path, "answer");
    fs::remove_dir_all(root).unwrap();
    result
}

#[test]
fn codex_requires_a_successful_turn_and_returns_the_agent_message() {
    let message = json!({"type":"item.completed","item":{"type":"agent_message","text":"Here is the answer.\n{\"answer\":\"done\"}"}});
    assert!(
        read(Provider::Codex, std::slice::from_ref(&message))
            .unwrap_err()
            .contains("successful final output")
    );
    let result = read(
        Provider::Codex,
        &[message, json!({"type":"turn.completed"})],
    )
    .unwrap();
    assert_eq!(result["answer"], "done");
}

#[test]
fn opencode_reassembles_multiple_text_events_and_requires_valid_json() {
    let first = json!({"type":"text","part":{"text":"{\"answer\":"}});
    let second = json!({"type":"text","part":{"text":"\"complete\"}"}});
    assert_eq!(
        read(Provider::OpenCode, &[first.clone(), second]).unwrap()["answer"],
        "complete"
    );
    assert!(read(Provider::OpenCode, &[first]).is_err());
    let huge = json!({"type":"text","part":{"text":"x".repeat(262145)}});
    assert!(
        read(Provider::OpenCode, &[huge])
            .unwrap_err()
            .contains("256 KiB")
    );
}

#[test]
fn provider_error_takes_precedence_over_an_earlier_valid_result() {
    let events = [
        json!({"type":"result","payload":{"answer":"done"}}),
        json!({"type":"error","error":{"message":"worker unavailable"}}),
    ];
    assert!(
        read(Provider::Custom, &events)
            .unwrap_err()
            .contains("worker unavailable")
    );
}
