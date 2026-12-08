//! Verify the operator CLI against an owned Git repository and deterministic agent.
#[path = "support/workflow.rs"]
mod support;

use serde_json::Value;
use std::{fs, path::Path, process::Command};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_agentconductor"))
}

fn call(args: &[&str]) -> String {
    let output = bin().args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn json_call(args: &[&str]) -> Value {
    serde_json::from_str(&call(args)).unwrap()
}

fn path(path: &Path) -> &str {
    path.to_str().unwrap()
}

#[test]
fn approved_run_exposes_review_evidence_and_requires_an_exact_candidate() {
    let (root, plan) = support::setup("shared");
    let plan_path = root.join("plan.json");
    let repo = root.join("repo");
    let run = root.join("run");
    fs::write(&plan_path, serde_json::to_vec(&plan).unwrap()).unwrap();

    let validate = json_call(&["validate", path(&plan_path)]);
    let digest = validate["plan_digest"].as_str().unwrap();
    let unauthorized = bin()
        .args(["run", path(&plan_path), path(&repo), path(&run), "stale"])
        .output()
        .unwrap();
    assert!(!unauthorized.status.success());
    assert!(String::from_utf8_lossy(&unauthorized.stderr).contains("exact plan digest"));
    assert!(!run.exists());

    let report = json_call(&["run", path(&plan_path), path(&repo), path(&run), digest]);
    assert_eq!(report["state"], "waiting_approval");
    let candidate = report["candidate"]["commit"].as_str().unwrap();
    let status = json_call(&["status", path(&run)]);
    assert_eq!(status["candidate"]["commit"], candidate);
    assert_eq!(
        json_call(&["approvals", path(&run)])["state"],
        "waiting_approval"
    );
    let sessions = call(&["sessions", path(&run)])
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(sessions.len(), 3);
    assert!(
        sessions
            .iter()
            .all(|row| row["attempt"] == 1 && row["state"] == "completed")
    );
    assert!(call(&["diff", path(&run)]).contains("+++ b/one.txt"));
    assert!(call(&["logs", path(&run), "one.txt"]).contains("\"type\":\"result\""));
    assert_eq!(
        json_call(&["progress", path(&run), "one.txt"])["attempt"],
        1
    );
    assert!(json_call(&["briefing", path(&run)]).is_object());
    assert!(json_call(&["tool-requests", path(&run)]).is_array());
    assert!(json_call(&["recall", path(&run), "one.txt"]).is_array());
    assert_eq!(
        json_call(&["knowledge-status", path(&run)]),
        serde_json::json!([])
    );

    let premature = bin().args(["merge", path(&run)]).output().unwrap();
    assert!(!premature.status.success());
    let stale = bin()
        .args(["approve", path(&run), "wrong"])
        .output()
        .unwrap();
    assert!(!stale.status.success());
    assert_eq!(
        json_call(&["status", path(&run)])["state"],
        "waiting_approval"
    );
    call(&["approve", path(&run), candidate]);
    call(&["merge", path(&run)]);
    assert_eq!(json_call(&["status", path(&run)])["state"], "completed");
    assert!(repo.join("one.txt").is_file());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn configuration_commands_preserve_profiles_on_bad_catalog_and_import_good_evidence() {
    let (root, _) = support::setup("shared");
    let profiles = root.join("profiles.json");
    let catalog = root.join("observed.json");
    call(&["profiles", path(&profiles)]);
    let initial = fs::read(&profiles).unwrap();
    let initial_profiles: Vec<Value> = serde_json::from_slice(&initial).unwrap();
    assert_eq!(
        initial_profiles
            .iter()
            .map(|profile| profile["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["claude", "codex", "opencode"]
    );
    let refusal = bin().args(["profiles", path(&profiles)]).output().unwrap();
    assert!(!refusal.status.success());
    assert_eq!(fs::read(&profiles).unwrap(), initial);

    for (models, source, now) in [
        (vec![], "fixture", 10),
        (vec!["--extra-flag"], "fixture", 10),
        (vec!["model"], "", 10),
    ] {
        fs::write(
            &catalog,
            serde_json::to_vec(&serde_json::json!({
                "models":models,"source":source,"queried_at":now,"cli_version":"test"
            }))
            .unwrap(),
        )
        .unwrap();
        let denied = bin()
            .args(["catalog-import", path(&profiles), "codex", path(&catalog)])
            .output()
            .unwrap();
        assert!(!denied.status.success());
        assert_eq!(fs::read(&profiles).unwrap(), initial);
    }
    fs::write(
        &catalog,
        br#"{"models":["test-model"],"source":"mock CLI","queried_at":10,"cli_version":"test"}"#,
    )
    .unwrap();
    call(&["catalog-import", path(&profiles), "codex", path(&catalog)]);
    let updated: Vec<Value> = serde_json::from_slice(&fs::read(&profiles).unwrap()).unwrap();
    assert_eq!(updated[0], initial_profiles[0]);
    assert_eq!(updated[2], initial_profiles[2]);
    assert_eq!(
        updated[1]["catalog"]["models"],
        serde_json::json!(["test-model"])
    );
    fs::remove_dir_all(root).unwrap();
}

#[path = "cli_contract/services.rs"]
mod services;

#[path = "cli_contract/planning.rs"]
mod planning;

#[path = "cli_contract/recovery.rs"]
mod recovery;

#[path = "cli_contract/guarded_commands.rs"]
mod guarded_commands;
