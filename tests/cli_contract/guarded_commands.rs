use super::*;
use agentconductor::workflow;
use std::io::Write;
use std::process::Stdio;

fn with_input(args: &[&str], input: &[u8]) -> std::process::Output {
    let mut child = bin()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[tokio::test]
async fn guarded_cli_rejects_invalid_requests_without_modifying_the_run() {
    let (root, plan) = support::setup("shared");
    let run = root.join("run");
    let report = workflow::run(plan, &root.join("repo"), &run, 5)
        .await
        .unwrap();
    let revision = workflow::revision(&report).unwrap();
    let args = ["tool-context", path(&run), "one.txt"];
    for input in [b"{invalid".as_slice(), b"{}".as_slice()] {
        let result = with_input(&args, input);
        assert!(!result.status.success());
    }
    let result = with_input(&args, &vec![b"x"[0]; 65537]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("exceeds 64 KiB"));

    for arguments in [
        vec!["tool-approve", path(&run), "unknown", "not-a-number"],
        vec!["tool-approve", path(&run), "unknown"],
        vec!["tool-reject", path(&run), "unknown"],
        vec!["tool-refresh", path(&run), "unknown"],
        vec![
            "scope-recovery",
            path(&run),
            "one.txt",
            "invalid",
            "not-json",
        ],
        vec![
            "scope-recovery",
            path(&run),
            "one.txt",
            "invalid",
            "[]",
            "not-json",
        ],
        vec!["review", path(&run), "missing"],
        vec!["apply-review", path(&run), "invalid"],
    ] {
        let result = bin().args(&arguments).output().unwrap();
        assert!(
            !result.status.success(),
            "unexpected success for {arguments:?}"
        );
    }
    let requests = json_call(&["tool-requests", path(&run)]);
    assert_eq!(requests, serde_json::json!([]));
    assert_eq!(
        workflow::revision(&workflow::load(&run).unwrap()).unwrap(),
        revision
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn startup_execution_requires_the_reviewed_plan_base_and_an_unpaused_phase_chain() {
    let (root, plan) = support::setup("shared");
    let repo = root.join("repo");
    let run = root.join("run");
    let plan_path = root.join("plan.json");
    fs::write(&plan_path, serde_json::to_vec(&plan).unwrap()).unwrap();
    let digest = json_call(&["validate", path(&plan_path)])["plan_digest"]
        .as_str()
        .unwrap()
        .to_string();
    let base = agentconductor::git::Repository::open(&repo)
        .unwrap()
        .head()
        .unwrap();
    let start = |approval: &str, head: &str| {
        bin()
            .args([
                "startup-run",
                path(&plan_path),
                path(&repo),
                path(&run),
                approval,
                head,
            ])
            .output()
            .unwrap()
    };

    let stale = start("not-the-plan", &base);
    assert!(!stale.status.success());
    assert!(String::from_utf8_lossy(&stale.stderr).contains("exact plan digest"));
    assert!(!run.exists());
    fs::write(root.join("phase-chain.stop"), "{}").unwrap();
    let paused = start(&digest, &base);
    assert!(!paused.status.success());
    assert!(String::from_utf8_lossy(&paused.stderr).contains("Phase chain is paused"));
    assert!(!run.exists());
    fs::remove_file(root.join("phase-chain.stop")).unwrap();

    let wrong_base = start(&digest, &"0".repeat(40));
    assert!(!wrong_base.status.success());
    assert!(String::from_utf8_lossy(&wrong_base.stderr).contains("base changed"));
    assert!(!repo.join("one.txt").exists());
    let accepted = start(&digest, &base);
    assert!(
        accepted.status.success(),
        "{}",
        String::from_utf8_lossy(&accepted.stderr)
    );
    let report: Value = serde_json::from_slice(&accepted.stdout).unwrap();
    assert_eq!(report["state"], "waiting_approval");
    let merge = bin().args(["merge", path(&run)]).output().unwrap();
    assert!(
        !merge.status.success(),
        "no merge without explicit approval"
    );
    fs::remove_dir_all(root).unwrap();
}
