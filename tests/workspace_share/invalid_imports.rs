use super::*;
use serde_json::{Value, json};
use std::fs;

#[test]
fn malformed_shared_settings_never_change_the_current_workspace() {
    let (root, plan) = support::setup("shared");
    let repo = root.join("repo").canonicalize().unwrap();
    let exe = Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let startup = Startup::open(&root.join("workspace"), exe).unwrap();
    mutate(
        &startup,
        json!({"kind":"save","config":{
            "name":"Team","goal":"keep me","coordinator":"mock",
            "profiles":plan.agents,"repository":repo,"workspace_mode":"shared"
        }}),
    )
    .unwrap();
    let shared = root.join("shared");
    fs::create_dir(&shared).unwrap();
    mutate(&startup, json!({"kind":"export_settings","folder":shared})).unwrap();
    let path = shared.join(FILE);
    let original: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let before = snapshot(&startup)["config"].clone();

    let mut bad_values = Vec::new();
    for (key, value_input) in [
        ("format", json!("unsupported")),
        ("agents", json!("not an array")),
        ("roles", json!("not roles")),
        ("coordinator", json!("missing-agent")),
        ("workspace_mode", json!("invalid")),
        ("messenger", json!("invalid")),
    ] {
        let mut value = original.clone();
        value[key] = value_input;
        bad_values.push(value);
    }
    for entry in [
        json!({"slug":"../escape","archive":"../escape.zip"}),
        json!({"slug":"valid","archive":"../other.zip"}),
        json!({"slug":"valid","archive":"valid.zip"}),
        json!({"archive":"missing-name.zip"}),
        json!({"slug":"missing-archive"}),
    ] {
        let mut value = original.clone();
        value["slugs"] = json!([entry]);
        bad_values.push(value);
    }
    for bad in bad_values {
        fs::write(&path, bad.to_string()).unwrap();
        assert!(
            mutate(
                &startup,
                json!({"kind":"import_settings","folder":shared,"keep_verified":false})
            )
            .is_err(),
            "accepted: {bad}"
        );
        assert_eq!(
            snapshot(&startup)["config"],
            before,
            "modified settings after: {bad}"
        );
    }

    fs::write(&path, "{broken json").unwrap();
    assert!(
        startup
            .dispatch(
                json!({"kind":"preview_settings","folder":shared})
                    .to_string()
                    .as_bytes()
            )
            .is_err()
    );
    fs::write(&path, "x".repeat(256 * 1024 + 1)).unwrap();
    assert!(
        startup
            .dispatch(
                json!({"kind":"preview_settings","folder":shared})
                    .to_string()
                    .as_bytes()
            )
            .is_err()
    );
    assert_eq!(snapshot(&startup)["config"], before);
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}
