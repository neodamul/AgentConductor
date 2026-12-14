#![cfg(unix)]
use agentconductor::ui::setup::Startup;
#[path = "support/workflow.rs"]
mod support;
#[test]
fn registration_is_persisted_redacted_and_revision_bound() {
    let (root, plan) = support::setup("shared");
    let dir = root.join("desktop");
    let exe = std::path::Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let startup = Startup::open(&dir, exe).unwrap();
    let before = startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    let mut profiles = plan.agents;
    profiles[0]
        .environment
        .insert("PRIVATE_CONTEXT".into(), "private-fixture-value".into());
    let config = serde_json::json!({"profiles":profiles,"repository":root.join("repo"),"goal":"Implement three files","coordinator":"mock","workspace_mode":"shared"});
    let save = serde_json::json!({"kind":"save","revision":before["revision"],"config":config});
    startup.dispatch(save.to_string().as_bytes()).unwrap();
    assert!(startup.dispatch(save.to_string().as_bytes()).is_err());
    let after = startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    assert!(!after.to_string().contains("private-fixture-value"));
    // DD-40: icons are offered only for built-in providers (DD-71: on request).
    let with_icons = startup
        .dispatch(br#"{"kind":"snapshot","icons":true}"#)
        .unwrap();
    assert!(with_icons["icons"].is_object());
    assert!(with_icons["icons"].get("custom").is_none());
    assert_eq!(after["config"]["goal"], "Implement three files");
    let mut invalid = config.clone();
    invalid["profiles"][0]["executable"] = serde_json::json!("bash");
    let save = serde_json::json!({"kind":"save","revision":after["revision"],"config":invalid});
    assert!(startup.dispatch(save.to_string().as_bytes()).is_err());
    assert_eq!(
        startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap()["revision"],
        after["revision"]
    );
    drop(startup);
    let reopened = Startup::open(&dir, exe).unwrap();
    assert_eq!(
        reopened.dispatch(br#"{"kind":"snapshot"}"#).unwrap()["config"]["goal"],
        "Implement three files"
    );
    std::fs::remove_dir_all(root).unwrap();
}

fn snapshot(startup: &Startup) -> serde_json::Value {
    startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap()
}
fn mutate(startup: &Startup, mut packet: serde_json::Value) -> Result<serde_json::Value, String> {
    packet["revision"] = snapshot(startup)["revision"].clone();
    startup.dispatch(packet.to_string().as_bytes())
}
fn wait(startup: &Startup) -> serde_json::Value {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let state = snapshot(startup);
        if state["job"]["state"] != "running" {
            return state;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
#[test]
fn read_only_planning_is_reviewed_and_exact_consent_starts_only_registered_profiles() {
    let (root, plan) = support::setup("shared");
    let mut profiles = plan.agents;
    let mut planner = profiles[0].clone();
    planner.id = "planner".into();
    planner.args = vec!["plan".into()];
    planner.permission_mode = "read_only".into();
    profiles.push(planner);
    let mut unused = profiles[0].clone();
    unused.id = "unused".into();
    unused.permission_mode = "unverified".into();
    unused.executable = "uninstalled-unused-cli".into();
    profiles.push(unused);
    let startup = Startup::open(
        &root.join("desktop"),
        std::path::Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    mutate(&startup,serde_json::json!({"kind":"save","config":{"profiles":profiles,"repository":root.join("repo"),"goal":"Create three scoped files","coordinator":"planner","workspace_mode":"worktree"}})).unwrap();
    mutate(&startup, serde_json::json!({"kind":"prepare"})).unwrap();
    let ready = wait(&startup);
    assert_eq!(ready["proposal"]["phase"], "ready");
    assert_eq!(
        ready["proposal"]["plan"]["tasks"].as_array().unwrap().len(),
        3
    );
    assert_eq!(ready["proposal"]["plan"]["workspace_mode"], "worktree");
    assert!(
        mutate(
            &startup,
            serde_json::json!({"kind":"start","digest":"not-approved"})
        )
        .is_err()
    );
    let review = std::path::PathBuf::from(ready["proposal"]["directory"].as_str().unwrap())
        .join("review.json");
    let original = std::fs::read(&review).unwrap();
    for (field, replacement) in [
        ("executable", serde_json::json!("unregistered-executable")),
        ("args", serde_json::json!(["altered-worker-args"])),
        ("permission_mode", serde_json::json!("read_only")),
    ] {
        let mut changed: serde_json::Value = serde_json::from_slice(&original).unwrap();
        assert_ne!(changed["agents"][0][field], replacement, "{field}");
        changed["agents"][0][field] = replacement;
        std::fs::write(&review, serde_json::to_vec_pretty(&changed).unwrap()).unwrap();
        let altered = snapshot(&startup);
        let error = mutate(
            &startup,
            serde_json::json!({"kind":"start","digest":altered["proposal"]["digest"]}),
        )
        .unwrap_err();
        assert_eq!(
            error,
            agentconductor::ui::messages::text(
                "native.reviewed_plan_changed_the_registered_profiles_or_goal"
            ),
            "{field}"
        );
    }
    std::fs::write(&review, original).unwrap();
    let tasks = ready["proposal"]["plan"]["tasks"].clone();
    mutate(
        &startup,
        serde_json::json!({"kind":"edit","tasks":tasks,"workspace_mode":"shared"}),
    )
    .unwrap();
    assert!(
        mutate(
            &startup,
            serde_json::json!({"kind":"start","digest":ready["proposal"]["digest"]})
        )
        .is_err()
    );
    let reviewed = snapshot(&startup);
    let mut profiles = reviewed["config"]["profiles"].clone();
    let planner = profiles
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|p| p["id"] == "planner")
        .unwrap();
    planner["read_only_args"] = serde_json::json!(["plan", "--readonly"]);
    mutate(
        &startup,
        serde_json::json!({"kind":"save_profiles","profiles":profiles}),
    )
    .unwrap();
    let after_profile_save = snapshot(&startup);
    assert_eq!(
        after_profile_save["proposal"]["digest"], reviewed["proposal"]["digest"],
        "coordinator-only args preserve the exact reviewed plan"
    );
    let accepted = mutate(
        &startup,
        serde_json::json!({"kind":"start","digest":reviewed["proposal"]["digest"]}),
    )
    .unwrap();
    let run_path = std::path::Path::new(accepted["run"].as_str().unwrap());
    let coordinator: agentconductor::plan::AgentProfile = serde_json::from_slice(
        &std::fs::read(agentconductor::native_guard::orchestrator_path(run_path)).unwrap(),
    )
    .unwrap();
    assert_eq!(
        coordinator.read_only_args,
        Some(vec!["plan".into(), "--readonly".into()])
    );
    let completed = wait(&startup);
    assert_eq!(completed["job"]["state"], "completed");
    let report =
        agentconductor::workflow::load(std::path::Path::new(accepted["run"].as_str().unwrap()))
            .unwrap();
    assert_eq!(report.state, "waiting_approval");
    assert_eq!(report.tests.len(), 3);
    assert_eq!(
        agentconductor::git::Repository::open(&root.join("repo"))
            .unwrap()
            .head()
            .unwrap(),
        report.base
    );
    drop(startup);
    let exe = std::path::Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let room = agentconductor::ui::Room::startup(&root.join("desktop"), exe).unwrap();
    assert!(
        room.dispatch(br#"{"kind":"open_run","path":"/untrusted"}"#)
            .is_err()
    );
    room.dispatch(br#"{"kind":"open_run"}"#).unwrap();
    let run = std::path::Path::new(accepted["run"].as_str().unwrap());
    assert!(agentconductor::ui::Room::open(run, exe).is_err());
    // Agent Room requests are marked; unmarked ones keep going to the workspace page.
    assert!(room.dispatch(br#"{"kind":"evidence","room":true}"#).is_ok());
    // User request 2026-10-14: the room stays open while the workspace page is shown, so the
    // run keeps its window lease and switching back is instant.
    room.dispatch(br#"{"kind":"home"}"#).unwrap();
    assert!(agentconductor::ui::Room::open(run, exe).is_err());
    assert!(room.dispatch(br#"{"kind":"snapshot"}"#).unwrap()["config"].is_object());
    room.dispatch(br#"{"kind":"open_run"}"#).unwrap();
    // DD-39: saving a new workspace draft must not orphan the started run.
    room.dispatch(br#"{"kind":"home"}"#).unwrap();
    let state = room.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    let mut config = state["config"].clone();
    config["goal"] = "Prepare the next goal".into();
    room.dispatch(
        serde_json::json!({"kind":"save","revision":state["revision"],"config":config})
            .to_string()
            .as_bytes(),
    )
    .unwrap();
    let saved = room.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    assert_eq!(saved["config"]["goal"], "Prepare the next goal");
    assert_eq!(saved["run_available"], true);
    room.dispatch(br#"{"kind":"open_run"}"#).unwrap();
    drop(room);
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn execution_rechecks_the_reviewed_repository_base_under_its_lease() {
    let (root, plan) = support::setup("shared");
    let repo = root.join("repo");
    let base = agentconductor::git::Repository::open(&repo)
        .unwrap()
        .head()
        .unwrap();
    let changed = std::process::Command::new("git")
        .args([
            "-C",
            repo.to_str().unwrap(),
            "commit",
            "--allow-empty",
            "-m",
            "Late repository change",
        ])
        .output()
        .unwrap();
    assert!(changed.status.success());
    let run = root.join("unexpected-run");
    assert!(
        agentconductor::workflow::run_reviewed(plan, &repo, &run, 5, &base)
            .await
            .err()
            .unwrap()
            .contains("repository base changed")
    );
    assert!(!run.exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[path = "startup/start_recovery.rs"]
mod start_recovery;
