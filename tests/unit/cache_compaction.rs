use super::*;
use serde_json::json;

#[test]
fn automatic_compaction_requires_current_idle_state_and_audits_only_evicted_cache() {
    let root = std::env::temp_dir().join(crate::native_guard::session_id().unwrap());
    let startup = Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    let pid = std::process::id();
    let owner = json!({
        "coordinator_pid":i32::MAX, "pid":pid, "process_group":pid, "phase":"terminal",
        "exit_code":0, "timed_out":false, "stopped":false
    });
    let caches: Vec<_> = (0..12)
        .map(|n| root.join(format!("quota-query-{n:02}")))
        .collect();
    for path in &caches {
        fs::create_dir(path).unwrap();
        fs::write(path.join("owner.json"), owner.to_string()).unwrap();
        fs::write(path.join("stdout.jsonl"), "disposable metadata").unwrap();
    }
    let reviewed = root.join("approved-plan.json");
    fs::write(&reviewed, "retained").unwrap();

    let current = startup.saved.lock().unwrap().clone();
    let mut stale = current.clone();
    stale.config.name.push_str(" (superseded)");
    startup.trim_metadata_cache(&stale).unwrap();
    assert_eq!(caches.iter().filter(|path| path.exists()).count(), 12);

    let deletion = startup.goal_deletion.lock().unwrap();
    startup.trim_metadata_cache(&current).unwrap();
    assert_eq!(caches.iter().filter(|path| path.exists()).count(), 12);
    drop(deletion);

    startup.trim_metadata_cache(&current).unwrap();
    assert_eq!(caches.iter().filter(|path| path.exists()).count(), 8);
    assert_eq!(fs::read_to_string(reviewed).unwrap(), "retained");
    assert!(fs::read_dir(&root).unwrap().all(|entry| {
        !entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("metadata-trash-")
    }));
    let store = crate::state::Store::open(root.join("state.sqlite")).unwrap();
    let records = store.audit("cache_cleanup", 10).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["removed"], 4);
    assert!(records[0]["bytes"].as_u64().is_some_and(|bytes| bytes > 0));
    drop((store, startup));
    fs::remove_dir_all(root).unwrap();
}
