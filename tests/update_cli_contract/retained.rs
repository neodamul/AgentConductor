use super::*;
use agentconductor::{ui::Room, workflow};

pub(super) fn verify_blocker(room: &Room, workspace: &Path) {
    let job = "coordinator-ui-retained";
    let process = workspace.join(job).join("process");
    fs::create_dir_all(&process).unwrap();
    let owner = process.join("owner.json");
    let terminal = json!({
        "coordinator_pid":std::process::id(),
        "pid":null,
        "process_group":null,
        "phase":"terminal",
        "exit_code":null,
        "termination_signal":null,
        "stopped":false,
        "timed_out":false,
    })
    .to_string();
    fs::write(&owner, &terminal).unwrap();
    let digest = workflow::digest(terminal.as_bytes());

    let send = |packet: Value| room.dispatch(packet.to_string().as_bytes());
    let blocked = send(json!({"kind":"apply_update"})).unwrap();
    assert!(blocked["blocked"].is_string());
    assert_eq!(
        blocked["retained_jobs"],
        json!([{"job":job,"digest":digest}])
    );
    assert!(send(json!({"kind":"discard_update_job","job":job,"digest":"old-digest"})).is_err());
    assert!(!process.join("update-discard.json").exists());

    let cleared = send(json!({"kind":"discard_update_job","job":job,"digest":digest})).unwrap();
    assert_eq!(cleared, json!({}));
    assert_eq!(fs::read_to_string(&owner).unwrap(), terminal);
    assert!(process.join("update-discard.json").is_file());

    let mut changed: Value = serde_json::from_str(&terminal).unwrap();
    changed["timed_out"] = true.into();
    fs::write(&owner, changed.to_string()).unwrap();
    let blocked_again = send(json!({"kind":"apply_update"})).unwrap();
    assert_ne!(blocked_again["retained_jobs"][0]["digest"], digest);
    fs::remove_dir_all(workspace.join(job)).unwrap();
}
