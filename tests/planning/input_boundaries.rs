use super::*;
use serde_json::json;

#[test]
fn invalid_reference_documents_do_not_create_plans_or_start_a_coordinator() {
    let (root, plan) = support::setup("shared");
    let startup = Startup::open(
        &root.join("desktop"),
        Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    let snapshot = || startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    let revision = snapshot()["revision"].clone();
    let config = json!({
        "profiles":plan.agents,"repository":root.join("repo"),
        "goal":"","coordinator":"mock","workspace_mode":"shared"
    });
    startup
        .dispatch(
            json!({"kind":"save","revision":revision,"config":config})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
    let document = root.join("reference.md");
    for body in [
        b"no heading here".to_vec(),
        b"#   \ncontent".to_vec(),
        vec![0xff, 0xfe],
        vec![b"x"[0]; 64 * 1024 + 1],
    ] {
        std::fs::write(&document, body).unwrap();
        let revision = snapshot()["revision"].clone();
        let result = startup.dispatch(
            json!({"kind":"read_plan","revision":revision,"path":document})
                .to_string()
                .as_bytes(),
        );
        assert!(result.is_err());
        let state = snapshot();
        assert_eq!(state["config"]["goal"], "");
        assert!(state["proposal"].is_null());
        assert!(state["job"].is_null());
    }
    std::fs::remove_file(&document).unwrap();
    let revision = snapshot()["revision"].clone();
    assert!(
        startup
            .dispatch(
                json!({"kind":"read_plan","revision":revision,"path":document})
                    .to_string()
                    .as_bytes()
            )
            .is_err()
    );
    assert!(snapshot()["proposal"].is_null());
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}
