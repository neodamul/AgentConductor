use super::*;
use serde_json::json;

#[test]
fn invalid_metadata_requests_do_not_create_a_job_or_queue() {
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "ac-metadata-invalid-{}",
        crate::native_guard::session_id().unwrap()
    ));
    let startup = Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    let mut saved: Saved = read(&root.join("startup.json")).unwrap();
    let custom: AgentProfile = serde_json::from_value(json!({
        "id":"local","parser":"custom","executable":"does-not-run","args":[]
    }))
    .unwrap();
    saved.config.profiles.push(custom);
    for (kind, agent) in [
        ("quota", "missing"),
        ("quota", "local"),
        ("catalog", "local"),
        ("unsupported", "local"),
    ] {
        assert!(
            startup
                .enqueue_metadata(&mut saved, kind, agent, false)
                .is_err(),
            "{kind} {agent}"
        );
        assert!(saved.quota_job.is_none());
        assert!(saved.metadata_queue.is_empty());
    }
    assert!(!root.join("quota-jobs").exists());
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}
