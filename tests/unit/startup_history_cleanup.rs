use super::*;

#[test]
fn unknown_run_ownership_stops_history_cleanup_until_it_can_be_verified() {
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "ac-history-cleanup-{}",
        crate::native_guard::session_id().unwrap()
    ));
    let workspace = root.join("workspace");
    let project = root.join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("source.txt"), "keep").unwrap();
    let exe = std::env::current_exe().unwrap();
    let startup = Startup::open(&workspace, &exe).unwrap();
    let saved: Saved = read(&workspace.join("startup.json")).unwrap();
    let history = workspace.join("folder-history");
    let unused = crate::folder::prepare(&project, &history).unwrap();
    assert!(unused.exists());
    let run = workspace.join("run-unknown");
    fs::create_dir(&run).unwrap();
    fs::write(run.join("report.json"), "{invalid").unwrap();

    assert!(startup.prune_history(&saved).is_err());
    assert!(unused.exists(), "unknown ownership preserves every history");
    assert_eq!(fs::read(project.join("source.txt")).unwrap(), b"keep");
    fs::remove_dir_all(run).unwrap();
    startup.prune_history(&saved).unwrap();
    assert!(!unused.exists(), "verified unused history is pruned");
    assert_eq!(fs::read(project.join("source.txt")).unwrap(), b"keep");
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}
