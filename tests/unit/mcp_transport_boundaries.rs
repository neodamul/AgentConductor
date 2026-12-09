use super::*;
use serde_json::json;

#[tokio::test]
async fn initialization_refuses_untrusted_server_responses_and_closes_processes() {
    let root = std::env::temp_dir().join(format!(
        "ac-mcp-transport-{}",
        crate::native_guard::session_id().unwrap()
    ));
    std::fs::create_dir(&root).unwrap();
    for (output, expected) in [
        (
            r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"unsupported"}}"#,
            "unsupported",
        ),
        (r#"{"jsonrpc":"2.0","id":2,"result":{}}"#, "unexpected MCP"),
        (
            r#"{"jsonrpc":"2.0","id":1,"error":{"code":-1}}"#,
            "JSON-RPC error",
        ),
        (r#"{"jsonrpc":"2.0","id":1}"#, "result missing"),
        ("not-json", "malformed JSONL"),
    ] {
        let script = format!("IFS= read -r request; printf %s\\\\n '{output}'; sleep 20");
        let config = super::super::Settings::parse(
            &json!({"mcp":{"fixture":{
                "type":"local","command":["/bin/sh","-c",script],"timeout":1000
            }}})
            .to_string(),
        )
        .unwrap();
        let start = std::time::Instant::now();
        let error = Client::open(&config.mcp["fixture"], &root)
            .await
            .err()
            .unwrap();
        assert!(error.contains(expected), "expected {expected}: {error}");
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
    }
    std::fs::remove_dir_all(root).unwrap();
}
