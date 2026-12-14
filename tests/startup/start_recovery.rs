use super::*;
use serde_json::json;
use std::path::Path;

#[test]
fn a_refused_launch_reopens_review_and_can_be_approved_again() {
    let (root, plan) = support::setup("shared");
    let mut profiles = plan.agents;
    let mut planner = profiles[0].clone();
    planner.id = "planner".into();
    planner.args = vec!["plan".into()];
    planner.permission_mode = "read_only".into();
    profiles.push(planner);
    let exe = Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let desktop = root.join("desktop");
    let startup = Startup::open(&desktop, exe).unwrap();
    mutate(&startup, json!({"kind":"save","config":{"profiles":profiles,"repository":root.join("repo"),"goal":"Create three scoped files","coordinator":"planner","workspace_mode":"worktree"}})).unwrap();
    mutate(&startup, json!({"kind":"prepare"})).unwrap();
    let ready = wait(&startup);
    assert_eq!(ready["proposal"]["phase"], "ready");
    let tasks = ready["proposal"]["plan"]["tasks"].clone();
    let mut missing = tasks.clone();
    missing[0]["test_command"] = json!([root.join("definitely-missing-test-command")]);
    mutate(
        &startup,
        json!({"kind":"edit","tasks":missing,"workspace_mode":"worktree"}),
    )
    .unwrap();
    let digest = snapshot(&startup)["proposal"]["digest"].clone();
    let first = mutate(&startup, json!({"kind":"start","digest":digest})).unwrap();
    let failed = wait(&startup);
    assert_eq!(failed["job"]["state"], "failed");
    assert!(
        failed["job"]["error"]
            .as_str()
            .unwrap()
            .contains("test_unrunnable")
    );
    assert!(
        !Path::new(first["run"].as_str().unwrap())
            .join("report.json")
            .exists()
    );
    assert!(
        !failed["job"]["error"]
            .as_str()
            .unwrap()
            .contains("Launch retry")
    );
    let old_run = Path::new(first["run"].as_str().unwrap());
    std::fs::create_dir(old_run).unwrap();
    std::fs::write(old_run.join("partial-evidence"), "keep").unwrap();
    drop(startup);

    let startup = Startup::open(&desktop, exe).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let ready = loop {
        let current = snapshot(&startup);
        if current["proposal"]["phase"] == "ready" {
            break current;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "failed start did not restore review: {}",
            current["proposal"]["phase"]
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    };
    assert_eq!(ready["proposal"]["digest"], digest);
    assert!(
        ready["job"]["error"]
            .as_str()
            .unwrap()
            .contains("test_unrunnable")
    );
    mutate(
        &startup,
        json!({"kind":"edit","tasks":tasks,"workspace_mode":"worktree"}),
    )
    .unwrap();
    let next = snapshot(&startup);
    let repository = root.join("repo");
    let lease =
        agentconductor::leases::WorkspaceLease::acquire(&repository, &root.join("hold")).unwrap();
    let run = root.join("retry-limit");
    let review = Path::new(next["proposal"]["directory"].as_str().unwrap()).join("review.json");
    let output = std::process::Command::new(exe)
        .arg("startup-run")
        .arg(review)
        .arg(repository)
        .arg(&run)
        .arg(next["proposal"]["digest"].as_str().unwrap())
        .arg(next["proposal"]["repository_base"].as_str().unwrap())
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert_eq!(error.matches("Launch retry").count(), 3, "{error}");
    assert!(!run.exists());
    drop(lease);
    let accepted = mutate(
        &startup,
        json!({"kind":"start","digest":next["proposal"]["digest"]}),
    )
    .unwrap();
    assert_ne!(accepted["run"], first["run"]);
    assert_eq!(wait(&startup)["job"]["state"], "completed");
    assert_eq!(
        std::fs::read_to_string(old_run.join("partial-evidence")).unwrap(),
        "keep"
    );
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}
