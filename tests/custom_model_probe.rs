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

#[tokio::test]
async fn explicit_recheck_runs_every_id_and_replaces_a_stale_success() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    let cli = root.join("cli.sh");
    let write_cli = |reject: &str| {
        fs::write(&cli, format!(
            "#!/bin/sh\ncat >/dev/null\n[ \"$2\" = '{reject}' ] && exit 2\necho '{{\"type\":\"done\"}}'\n"
        )).unwrap();
        fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();
    };
    write_cli("none");
    let mut agent = profile(cli.to_str().unwrap());
    let mut catalog = models::discover(&agent, &root.join("initial"))
        .await
        .unwrap();
    for check in catalog.checks.values_mut() {
        assert!(check.verified);
        check.checked_at = 1;
    }
    agent.catalog = Some(catalog);
    write_cli("bad");

    let cached_dir = root.join("cached");
    let cached = models::discover(&agent, &cached_dir).await.unwrap();
    assert_eq!(fs::read_dir(cached_dir).unwrap().count(), 0);
    assert!(cached.checks["bad"].verified);

    let profiles = root.join("profiles.json");
    fs::write(&profiles, serde_json::to_vec(&[agent]).unwrap()).unwrap();
    let rechecked_dir = root.join("rechecked");
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_agentconductor"))
        .arg("models-verify")
        .arg(&profiles)
        .arg("local")
        .arg(&rechecked_dir)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read_dir(rechecked_dir).unwrap().count(), 3);
    let updated: Vec<AgentProfile> = serde_json::from_slice(&fs::read(profiles).unwrap()).unwrap();
    assert!(updated[0].validate_model("good").is_ok());
    assert!(updated[0].validate_model("bad").is_err());
    assert!(
        updated[0]
            .catalog
            .as_ref()
            .unwrap()
            .checks
            .values()
            .all(|check| check.checked_at > 1)
    );
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn probe_uses_the_profile_timeout_and_reports_the_actual_limit() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    let cli = root.join("cli.sh");
    // Set this for the issue's full one-minute acceptance scenario; keep routine tests fast.
    let delay = if std::env::var_os("AC_TEST_SLOW_MODEL").is_some() {
        61
    } else {
        2
    };
    fs::write(
        &cli,
        format!("#!/bin/sh\ncat >/dev/null\nsleep {delay}\necho '{{\"type\":\"done\"}}'\n"),
    )
    .unwrap();
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();
    let mut agent = profile(cli.to_str().unwrap());
    agent.catalog.as_mut().unwrap().models = vec!["good".into()];
    agent.model_probe_timeout_seconds = Some(1);
    let timed_out = models::discover(&agent, &root.join("short")).await.unwrap();
    assert_eq!(
        timed_out.checks["good"].reason,
        "the probe timed out after 1 s"
    );
    agent.model_probe_timeout_seconds = None;
    let accepted = models::discover(&agent, &root.join("default"))
        .await
        .unwrap();
    assert!(
        accepted.checks["good"].verified,
        "{:?}",
        accepted.checks["good"]
    );
    agent.model_probe_timeout_seconds = Some(0);
    assert!(
        models::discover(&agent, &root.join("invalid"))
            .await
            .is_err()
    );
    fs::remove_dir_all(root).unwrap();
}
