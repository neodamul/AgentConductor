//! Local model, quota and MCP contracts through the distributed executable.
use super::*;
use agentconductor::{protocol::Provider, quota, state::Store};
use serde_json::json;

fn python() -> &'static str {
    if cfg!(windows) { "python" } else { "python3" }
}

fn save(path: &Path, value: &impl serde::Serialize) {
    fs::write(path, serde_json::to_vec(value).unwrap()).unwrap();
}

#[test]
fn discovered_models_are_returned_and_saved_with_provenance() {
    let (root, mut plan) = support::setup("shared");
    plan.agents[0].parser = Provider::Codex;
    let profiles = root.join("profiles.json");
    save(&profiles, &plan.agents);
    let catalog = json_call(&[
        "models-discover",
        path(&profiles),
        "mock",
        path(&root.join("catalog")),
    ]);
    assert_eq!(catalog["models"], json!(["local/one", "local/two"]));
    assert_eq!(catalog["cli_version"], "mock 0.1");
    let saved: Vec<Value> = serde_json::from_slice(&fs::read(profiles).unwrap()).unwrap();
    assert_eq!(saved[0]["catalog"], catalog);
    assert_eq!(saved[0]["executable"], json!(plan.agents[0].executable));
    assert!(root.join("catalog/query-stdout.jsonl").is_file());
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn quota_commands_persist_named_metadata_without_invalidating_review() {
    use agentconductor::workflow;

    let (root, mut plan) = support::setup("shared");
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let mut profile = plan.agents[0].clone();
    profile.executable = python().into();
    let payload = json!({"quota":{"source":"local fixture","observed_at":now,"windows":[],
        "plan_type":"enterprise","budgets":[]}});
    profile.quota_command = Some(
        serde_json::from_value(json!({
            "args":["-c", "import sys; print(sys.argv[1])", payload.to_string()],
            "output_pointer":"/quota"
        }))
        .unwrap(),
    );
    save(
        &root.join("startup.json"),
        &json!({"config":{
            "repository":root.join("repo"),"goal":"fixture","coordinator":"mock","profiles":[profile]
        }}),
    );
    let unknown = bin()
        .args(["workspace-quota", path(&root), "other"])
        .output()
        .unwrap();
    assert!(!unknown.status.success());
    assert!(!root.join("quota.sqlite").exists());
    call(&["workspace-quota", path(&root), "mock"]);
    let store = Store::open(root.join("quota.sqlite")).unwrap();
    let observed = quota::stored(&store, &profile, now).unwrap();
    assert_eq!(observed["source"], "local fixture");
    assert_eq!(observed["plan_type"], "enterprise");
    drop(store);

    profile.id = "account".into();
    plan.agents.push(profile);
    let run = root.join("run");
    let report = workflow::run(plan, &root.join("repo"), &run, 5)
        .await
        .unwrap();
    assert_eq!(report.state, "waiting_approval");
    let revision = workflow::revision(&report).unwrap();
    let quota = json_call(&[
        "ui-action",
        path(&run),
        &revision,
        "quota-refresh",
        "account",
    ]);
    assert_eq!(quota["plan_type"], "enterprise");
    assert_eq!(quota["source"], "local fixture");
    assert_eq!(
        workflow::revision(&workflow::load(&run).unwrap()).unwrap(),
        revision
    );
    assert!(
        fs::read_dir(&run).unwrap().all(|entry| {
            !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("quota-query-")
        }),
        "temporary provider output is removed after metadata is persisted"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn mcp_preview_and_retry_are_audited_without_including_the_document_body() {
    let (root, _) = support::setup("shared");
    let project = root.join("repo");
    let server = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/support/mcp_server.py");
    let coordinator = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/support/mcp_coordinator.py"
    );
    let trace = root.join("mcp-trace");
    save(
        &root.join("startup.json"),
        &json!({"config":{
            "repository":project,"goal":"Read [Jira:AC-1]","coordinator":"coordinator",
            "profiles":[{"id":"coordinator","executable":python(),"args":[coordinator,"schema_inline"],"parser":"custom",
                "input_mode":"stdin","permission_mode":"read_only","read_only_args":[coordinator,"schema_inline","--read-only"]}],
            "mcp":{"docs":{"type":"local","command":[python(),server,"sources",trace]}},
            "goal_sources":{}
        }}),
    );
    let bad = bin()
        .args(["mcp-import", path(&root), "../preview.json"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(!root.join("preview.json").exists());
    let discovered = json_call(&["mcp-discover", path(&root), "catalog-docs.json", "docs"]);
    assert_eq!(discovered["artifact"], "catalog-docs.json");
    let first = json_call(&["mcp-import", path(&root), "preview-first.json"]);
    let second = json_call(&[
        "mcp-import",
        path(&root),
        "preview-second.json",
        "preview-first.json",
    ]);
    for saved in [first, second] {
        let source: Value = serde_json::from_slice(
            &fs::read(root.join("mcp").join(saved["artifact"].as_str().unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(source["records"].as_array().unwrap().len(), 1);
        assert_eq!(source["failures"], json!([]));
    }
    let store = Store::open(root.join("state.sqlite")).unwrap();
    let records = store.audit("mcp_read_tool", 10).unwrap();
    assert_eq!(records.len(), 2);
    for item in records {
        assert_eq!(item["status"], "read");
        assert_eq!(item["sha256"].as_str().unwrap().len(), 64);
        assert!(!item.to_string().contains("Replay is rejected"));
    }
    drop(store);
    fs::remove_dir_all(root).unwrap();
}
