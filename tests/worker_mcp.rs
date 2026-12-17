//! GitHub #1345: phase/task workers skip MCP servers unless the task names MCP or a configured server.
use agentconductor::{mcp::worker_off, plan::AgentProfile};
use serde_json::json;
use std::{collections::BTreeMap, fs, path::Path};

fn profile(parser: &str, home: &Path) -> AgentProfile {
    serde_json::from_value(json!({
        "id":"a","executable":"/bin/agent","args":[],"parser":parser,
        "environment":{"HOME":home},
        "catalog":{"source":"fixture","models":["m1"],"queried_at":0,"cli_version":"1"}
    }))
    .unwrap()
}

fn run(
    p: &AgentProfile,
    prompt: &str,
    workspace: &Path,
) -> (bool, Vec<String>, BTreeMap<String, String>) {
    let (mut args, mut env) = (vec![], p.environment.clone());
    env.remove("HOME");
    let off = worker_off(p, prompt, workspace, workspace, &mut args, &mut env).unwrap();
    (off, args, env)
}

#[test]
fn workers_skip_mcp_unless_the_task_names_mcp_or_a_configured_server() {
    let root = std::env::temp_dir().join(format!("ac-worker-mcp-{}", std::process::id()));
    let (home, ws) = (root.join("home"), root.join("ws"));
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::create_dir_all(home.join(".config/opencode")).unwrap();
    fs::create_dir_all(&ws).unwrap();
    fs::write(home.join(".codex/config.toml"), "model = \"x\"\n[mcp_servers.jira]\ncommand = \"j\"\n[mcp_servers.jira.env]\nA = \"1\"\n[mcp_servers.\"linear\"]\nurl = \"u\"\n").unwrap();
    fs::write(
        home.join(".config/opencode/opencode.json"),
        r#"{"mcp":{"jira":{"type":"local","command":["j"]}}}"#,
    )
    .unwrap();
    fs::write(ws.join("startup.json"), r#"{"config":{"mcp":{"atlassian":{"type":"remote","url":"https://confluence.corp.example/mcp"}},"goal_sources":{}}}"#).unwrap();

    let codex = profile("codex", &home);
    let (off, args, _) = run(&codex, "Edit src/lib.rs", &ws);
    assert!(off);
    assert_eq!(
        args,
        [
            "-c",
            "mcp_servers.jira.enabled=false",
            "-c",
            "mcp_servers.linear.enabled=false"
        ]
    );
    // CLI server name, app server host and the word MCP each keep the servers (Korean text around them too).
    for prompt in [
        "Jira 티켓을 읽어",
        "Summarize the Confluence page",
        "MCP로 조회해",
        "Use the atlassian tools",
    ] {
        let (off, args, _) = run(&codex, prompt, &ws);
        assert!(!off && args.is_empty(), "{prompt}");
    }

    let (off, args, env) = run(&profile("opencode", &home), "Edit src/lib.rs", &ws);
    assert!(off && args.is_empty());
    let content: serde_json::Value = serde_json::from_str(&env["OPENCODE_CONFIG_CONTENT"]).unwrap();
    assert_eq!(content, json!({"mcp":{"jira":{"enabled":false}}}));

    let (off, args, _) = run(&profile("claude", &home), "Edit src/lib.rs", &ws);
    assert!(off);
    assert_eq!(
        args,
        ["--strict-mcp-config", "--mcp-config", "{\"mcpServers\":{}}"]
    );

    let (off, args, env) = run(&profile("custom", &home), "Edit src/lib.rs", &ws);
    assert!(!off && args.is_empty() && env.is_empty());
    fs::remove_dir_all(&root).unwrap();
}
