//! DD-131: full access belongs to the standard Claude and Codex executables only.
use agentconductor::ui::setup::Startup;
use serde_json::json;

fn save(startup: &Startup, executable: &str) -> serde_json::Value {
    let state = startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    let mut config = state["config"].clone();
    config["profiles"] = json!([{
        "id": "codex",
        "executable": executable,
        "args": ["exec", "-", "--json", "--dangerously-bypass-approvals-and-sandbox"],
        "parser": "codex",
        "permission_mode": "unverified"
    }]);
    config["coordinator"] = "codex".into();
    startup
        .dispatch(
            json!({"kind":"save","revision":state["revision"],"config":config})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
    startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap()["config"]["profiles"][0].clone()
}

#[test]
fn only_the_codex_executable_keeps_full_access_and_another_falls_back_to_the_sandbox() {
    let root = std::env::temp_dir().join(format!(
        "ac-full-access-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    std::fs::create_dir(&root).unwrap();
    let startup = Startup::open(
        &root,
        std::path::Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();

    let codex = save(&startup, "codex");
    assert_eq!(codex["permission_mode"], "full_access");
    assert_eq!(
        codex["args"],
        json!([
            "exec",
            "-",
            "--json",
            "--dangerously-bypass-approvals-and-sandbox"
        ])
    );

    // A replaced executable (for example a test fixture) never inherits the bypass flags.
    let other = save(&startup, "quota-fixture");
    assert_eq!(other["permission_mode"], "operator_auto_approve");
    assert_eq!(
        other["args"],
        json!(["exec", "-", "--json", "--sandbox", "workspace-write"])
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn new_claude_profiles_use_the_pinned_callback_and_saved_full_access_stays_explicit() {
    use agentconductor::{adapters, protocol::Provider};
    use std::{fs, path::Path};
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    let exe = Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let startup = Startup::open(&root, exe).unwrap();
    let snapshot = || startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    let state = snapshot();
    let claude = state["templates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["parser"] == "claude")
        .unwrap();
    let pinned = adapters::invocation(Provider::Claude, None, "{task_file}")
        .unwrap()
        .args;
    assert_eq!(claude["permission_mode"], "native_callback");
    assert_eq!(claude["args"], json!(pinned));
    let mut config = state["config"].clone();
    let full = adapters::full_access_args(Provider::Claude).unwrap();
    config["profiles"] = json!([
        {"id":"new-claude","parser":"claude","executable":"claude","args":pinned,"permission_mode":"unverified"},
        {"id":"saved-claude","parser":"claude","executable":"claude","args":full,"permission_mode":"full_access"},
    ]);
    config["coordinator"] = "new-claude".into();
    startup
        .dispatch(
            json!({"kind":"save","revision":state["revision"],"config":config})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
    let profiles = snapshot()["config"]["profiles"].clone();
    assert_eq!(profiles[0]["permission_mode"], "native_callback");
    assert_eq!(profiles[0]["args"], json!(pinned));
    assert_eq!(profiles[1]["permission_mode"], "full_access");
    assert_eq!(profiles[1]["args"], json!(full));
    drop(startup);
    let reopened = Startup::open(&root, exe).unwrap();
    let state = reopened.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    assert_eq!(state["config"]["profiles"], profiles);
    drop(reopened);
    fs::remove_dir_all(root).unwrap();
}
