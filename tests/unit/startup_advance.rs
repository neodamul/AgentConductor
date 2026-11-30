use super::*;
use std::{sync::mpsc, time::Duration};

#[test]
fn settings_save_while_background_advance_is_waiting() {
    let root = std::env::temp_dir().join(crate::native_guard::session_id().unwrap());
    let mut startup = Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    // The test drives the single worker through a barrier. Seed a real terminal
    // planner and leave its plan invalid, so a stale observation is unmistakable.
    startup.advance_worker = None;
    let directory = root.join("plan-fixture");
    fs::create_dir_all(directory.join(".git")).unwrap();
    fs::write(
        directory.join(".git/HEAD"),
        "0123456789012345678901234567890123456789",
    )
    .unwrap();
    write(
        &directory.join("plan.json"),
        &Plan {
            goal: "A different Goal".into(),
            agents: vec![],
            tasks: vec![],
            workspace_mode: WorkspaceMode::Shared,
        },
    )
    .unwrap();
    let process = root.join("coordinator-ui-done/process");
    fs::create_dir_all(&process).unwrap();
    let pid = std::process::id();
    write(
        &process.join("owner.json"),
        &serde_json::json!({
            "coordinator_pid":pid, "pid":pid, "process_group":pid,
            "phase":"terminal", "exit_code":0, "stopped":false, "timed_out":false,
        }),
    )
    .unwrap();
    {
        let mut saved = startup.saved.lock().unwrap();
        saved.job = Some(StoredJob {
            id: "done".into(),
            operation: "plan".into(),
            started_ms: 1,
        });
        saved.proposal = Some(Proposal {
            workspace: Some(directory.clone()),
            directory: directory.clone(),
            repository_base: String::new(),
            run: root.join("run-fixture"),
            phase: "planning".into(),
            slug: None,
            slug_phase: None,
        });
        startup.store(&saved).unwrap();
    }
    let startup = std::sync::Arc::new(startup);
    let snapshot = startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap();
    let mut config = snapshot["config"].clone();
    config["name"] = "Saved during advance".into();
    config["goal"] = "Keep the replacement Goal".into();
    let request =
        serde_json::json!({"kind":"save","revision":snapshot["revision"],"config":config});
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let advancing = startup.clone();
    let worker = std::thread::spawn(move || {
        advancing.advance_once(|| {
            entered_tx.send(()).unwrap();
            release_rx.recv().unwrap();
        })
    });
    entered_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let (saved_tx, saved_rx) = mpsc::channel();
    let saving = startup.clone();
    let save = std::thread::spawn(move || {
        saved_tx
            .send(saving.dispatch(&serde_json::to_vec(&request).unwrap()))
            .unwrap();
    });
    let saved = saved_rx.recv_timeout(Duration::from_secs(2));
    release_tx.send(()).unwrap();
    let advanced = worker.join().unwrap();
    save.join().unwrap();
    assert_eq!(
        saved.expect("Save waited for background advance").unwrap()["saved"],
        true
    );
    advanced.unwrap();
    assert_eq!(
        startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap()["config"]["name"],
        "Saved during advance"
    );
    assert!(startup.advance_error.lock().unwrap().is_none());
    assert!(!directory.join("review.json").exists());
    let saved = startup.saved.lock().unwrap();
    assert_eq!(saved.config.goal, "Keep the replacement Goal");
    assert!(saved.proposal.is_none());
    drop(saved);
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}
