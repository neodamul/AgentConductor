//! GitHub #1230: the Room's native_callback switch also updates the workspace agent settings.
use super::*;

#[test]
fn the_switch_moves_a_full_access_claude_agent_to_the_pinned_callback_and_stores_it() {
    let root = std::env::temp_dir().join(format!(
        "ac-permission-switch-{}",
        crate::native_guard::session_id().unwrap()
    ));
    let startup = Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    let full: AgentProfile = serde_json::from_value(serde_json::json!({"id":"claude","parser":"claude","executable":"claude",
        "args":crate::adapters::full_access_args(crate::protocol::Provider::Claude).unwrap(),"permission_mode":"full_access"})).unwrap();
    let mut codex = full.clone();
    codex.id = "other".into();
    codex.parser = crate::protocol::Provider::Codex;
    codex.permission_mode = "native_sandbox".into();
    {
        let mut saved = startup.saved.lock().unwrap();
        saved.config.profiles = vec![full, codex.clone()];
        saved.config.coordinator = "claude".into();
        startup.store(&saved).unwrap();
    }
    startup.use_native_callback("other").unwrap();
    startup.use_native_callback("claude").unwrap();
    let pinned =
        crate::adapters::invocation(crate::protocol::Provider::Claude, None, "{task_file}")
            .unwrap()
            .args;
    let check = |profiles: &[AgentProfile]| {
        assert_eq!(profiles[0].permission_mode, "native_callback");
        assert_eq!(profiles[0].args, pinned);
        assert_eq!(
            profiles[1].permission_mode, codex.permission_mode,
            "other agents stay"
        );
    };
    check(&startup.saved.lock().unwrap().config.profiles);
    let stored: Saved =
        serde_json::from_slice(&std::fs::read(root.join("startup.json")).unwrap()).unwrap();
    check(&stored.config.profiles);
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}
