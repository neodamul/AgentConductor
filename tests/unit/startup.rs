#[test]
fn oversized_settings_leave_no_pending_file_or_partial_update() {
    let root = std::env::temp_dir().join(format!(
        "ac-startup-write-{}",
        crate::native_guard::session_id().unwrap()
    ));
    std::fs::create_dir(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let path = root.join("startup.json");
    super::write(&path, &"original").unwrap();
    let original = std::fs::read(&path).unwrap();
    assert!(
        super::write(&path, &"x".repeat(65536))
            .unwrap_err()
            .contains(crate::ui::messages::text(
                "native.startup_document_exceeds_64_kib"
            ))
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
    std::fs::remove_dir_all(root).unwrap();
}

// A retained terminal record is the original wait result, even when its numeric PID is reused.
#[test]
fn finished_startup_job_does_not_hold_update_on_pid_reuse() {
    let root = std::env::temp_dir().join(crate::native_guard::session_id().unwrap());
    let startup = super::Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    let root = root.canonicalize().unwrap();
    let pid = std::process::id();
    let path = root.join("coordinator-ui-66fce469-c9d6-4ea4-add7-56b641293142/process");
    std::fs::create_dir_all(&path).unwrap();
    let owner = serde_json::json!({
        "coordinator_pid": pid, "pid": pid, "process_group": pid, "process_created_at": 1,
        "phase": "terminal", "exit_code": 1, "timed_out": false, "stopped": false
    });
    for owner in [
        owner.clone(),
        serde_json::json!({
            "coordinator_pid": pid, "pid": pid, "process_group": pid,
            "phase": "terminal", "exit_code": 1, "timed_out": false, "stopped": false
        }),
    ] {
        super::write(&path.join("owner.json"), &owner).unwrap();
        assert!(startup.update_blockers().is_empty());
        assert!(startup.ensure_no_live_jobs().is_ok());
    }
    let mut running = owner;
    running["phase"] = "running".into();
    running["process_created_at"] = serde_json::Value::Null;
    running["exit_code"] = serde_json::Value::Null;
    super::write(&path.join("owner.json"), &running).unwrap();
    assert!(!startup.update_blockers().is_empty());
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn update_discard_is_bound_to_inconclusive_terminal_record_and_keeps_logs() {
    use crate::ui::update_guard::Blocker;
    let root = std::env::temp_dir().join(crate::native_guard::session_id().unwrap());
    let startup = super::Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    let root = root.canonicalize().unwrap();
    let job = "coordinator-ui-66fce469-c9d6-4ea4-add7-56b641293142";
    let process = root.join(job).join("process");
    std::fs::create_dir_all(&process).unwrap();
    let path = process.join("owner.json");
    let log = process.join("stderr.log");
    std::fs::write(&log, "diagnostic").unwrap();
    let pid = std::process::id();
    let mut owner = serde_json::json!({
        "coordinator_pid": pid, "pid": pid, "process_group": null,
        "phase": "terminal", "exit_code": null, "timed_out": false, "stopped": false
    });
    super::write(&path, &owner).unwrap();
    let blockers = startup.update_blockers();
    let [
        Blocker::Retained {
            job: named, digest, ..
        },
    ] = blockers.as_slice()
    else {
        panic!("expected one named inconclusive terminal record");
    };
    assert_eq!(named, job);
    assert!(startup.discard_update_job("../outside", digest).is_err());
    assert!(startup.discard_update_job(job, "changed").is_err());
    startup.discard_update_job(job, digest).unwrap();
    assert!(startup.update_blockers().is_empty());
    assert!(startup.ensure_no_live_jobs().is_ok());
    assert!(path.is_file());
    assert_eq!(std::fs::read_to_string(log).unwrap(), "diagnostic");
    drop(startup);

    let startup = super::Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    assert!(
        startup.update_blockers().is_empty(),
        "acknowledgement survives restart"
    );
    owner["phase"] = "running".into();
    owner["process_group"] = pid.into();
    super::write(&path, &owner).unwrap();
    assert!(matches!(
        startup.update_blockers().as_slice(),
        [Blocker::Active { .. }]
    ));
    assert!(startup.discard_update_job(job, digest).is_err());
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn preboot_startup_record_does_not_probe_a_reused_pid() {
    let root = std::env::temp_dir().join(crate::native_guard::session_id().unwrap());
    let startup = super::Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    let root = root.canonicalize().unwrap();
    let path = root.join("coordinator-ui-old-boot/process");
    std::fs::create_dir_all(&path).unwrap();
    let owner = path.join("owner.json");
    let pid = std::process::id();
    super::write(
        &owner,
        &serde_json::json!({
            "coordinator_pid":pid, "pid":pid, "process_group":pid, "phase":"running",
            "exit_code":null, "stopped":false, "timed_out":false
        }),
    )
    .unwrap();
    std::fs::OpenOptions::new()
        .write(true)
        .open(owner)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1))
        .unwrap();
    assert!(startup.ensure_no_live_jobs().is_ok());
    {
        let mut saved = startup.saved.lock().unwrap();
        saved.job = Some(super::StoredJob {
            id: "old-boot".into(),
            operation: "plan".into(),
            started_ms: 1,
        });
        assert_eq!(startup.job(&saved).unwrap()["state"], "interrupted");
    }
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}
