#![cfg(unix)]
//! GitHub #1340: a custom CLI's hand-typed model IDs are offered only after one probe run accepted them.
use agentconductor::{models, plan::AgentProfile};
use serde_json::json;
use std::{fs, os::unix::fs::PermissionsExt};

fn profile(executable: &str) -> AgentProfile {
    serde_json::from_value(json!({
        "id":"local","parser":"custom","executable":executable,"args":["--model","{model}"],
        "event_types":{"done":"result","failure":"error"},
        "catalog":{"models":["good","bad","quiet"],"source":"Operator-configured","queried_at":1,"cli_version":"n/a","origin":"manual"}
    }))
    .unwrap()
}

#[tokio::test]
async fn probe_marks_each_manual_id_and_only_verified_ids_validate() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    let cli = root.join("cli.sh");
    // "bad" warns, prints an error event and still exits 0; "quiet" never reports a result.
    fs::write(
        &cli,
        "#!/bin/sh\ncat >/dev/null\ncase \"$2\" in\n good) echo '{\"type\":\"done\"}';;\n bad) echo 'warning: model bad is not supported' >&2; echo '{\"type\":\"failure\",\"message\":\"model bad is not supported\"}';;\nesac\nexit 0\n",
    )
    .unwrap();
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();
    let mut agent = profile(cli.to_str().unwrap());
    for model in ["good", "bad", "quiet"] {
        assert!(
            agent
                .validate_model(model)
                .unwrap_err()
                .contains("not verified")
        );
    }

    let catalog = models::discover(&agent, &root.join("probe")).await.unwrap();
    assert!(catalog.checks["good"].verified);
    assert_eq!(catalog.checks["bad"].reason, "model bad is not supported");
    assert_eq!(
        catalog.checks["quiet"].reason,
        "the CLI returned no result event"
    );
    agent.catalog = Some(catalog);
    agent.validate_model("good").unwrap();
    assert!(agent.validate_model("bad").is_err());
    assert!(agent.validate_model("quiet").is_err());

    // The cached result belongs to this executable; another executable makes it stale.
    agent.executable = "/bin/true".into();
    assert!(agent.validate_model("good").is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_rejection_line_naming_the_model_fails_even_with_a_result_and_exit_zero() {
    let agent = profile("/bin/true");
    let stdout = b"{\"type\":\"done\"}\n";
    assert!(models::judge_probe(&agent, "good", stdout, b"", Some(0), false).is_ok());
    assert_eq!(
        models::judge_probe(
            &agent,
            "bad",
            stdout,
            b"Error: unknown model bad\n",
            Some(0),
            false
        )
        .unwrap_err(),
        "Error: unknown model bad"
    );
    assert!(models::judge_probe(&agent, "good", stdout, b"", Some(0), true).is_err());
    assert_eq!(
        models::judge_probe(&agent, "good", b"", b"boom", Some(2), false).unwrap_err(),
        "boom"
    );
}
