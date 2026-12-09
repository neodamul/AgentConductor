use super::*;

#[tokio::test]
async fn worktree_merge_compacts_private_copies_and_retains_review_evidence() {
    use agentconductor::git::Repository;

    let (root, plan) = support::setup("worktree");
    let project = root.join("repo");
    std::fs::remove_dir_all(project.join(".git")).unwrap();
    std::fs::create_dir(project.join("assets")).unwrap();
    std::fs::write(project.join("assets/keep.txt"), "keep").unwrap();
    let source = folder::prepare(&project, &root.join("private")).unwrap();
    let run = root.join("run");
    let report = workflow::run(plan, &source, &run, 10).await.unwrap();
    assert_eq!(report.state, "waiting_approval", "{:?}", report.error);
    assert!(!project.join("one.txt").exists());
    let candidate = report.candidate.unwrap();
    workflow::approve(&run, &candidate.commit).unwrap();
    workflow::merge(&run).unwrap();

    let completed = workflow::load(&run).unwrap();
    assert_eq!(completed.state, "completed");
    assert_eq!(completed.error, None);
    assert_eq!(
        std::fs::read(project.join("one.txt")).unwrap(),
        b"implemented\n"
    );
    assert_eq!(
        std::fs::read(project.join("assets/keep.txt")).unwrap(),
        b"keep"
    );
    assert!(!source.join("assets").exists());
    assert!(!source.join("base.txt").exists());
    assert_eq!(
        Repository::open(&source)
            .unwrap()
            .text(&["cat-file", "-t", &candidate.commit])
            .unwrap(),
        "commit"
    );
    assert!(run.join("state.sqlite").is_file());
    assert_eq!(completed.tests.len(), 3);
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn a_late_write_failure_restores_earlier_changes_and_keeps_the_backups() {
    use std::{fs, os::unix::fs::PermissionsExt};

    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    let project = root.join("project");
    let locked = project.join("z");
    fs::create_dir_all(&locked).unwrap();
    fs::write(project.join("a.txt"), "old a").unwrap();
    fs::write(locked.join("b.txt"), "old b").unwrap();
    let workspace = folder::prepare(&project, &root.join("private")).unwrap();
    let git = agentconductor::git::Repository::open(&workspace).unwrap();
    let source = folder::load(&workspace).unwrap().unwrap();
    fs::write(workspace.join("a.txt"), "new a").unwrap();
    fs::write(workspace.join("z/b.txt"), "new b").unwrap();
    let candidate = git
        .snapshot(
            &source.base,
            &["a.txt".into(), "z/b.txt".into()],
            &root.join("index"),
        )
        .unwrap();
    assert_eq!(candidate.changed, ["a.txt", "z/b.txt"]);
    let run = root.join("run");
    fs::create_dir(&run).unwrap();
    let original_permissions = fs::metadata(&locked).unwrap().permissions();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let probe = fs::File::create_new(locked.join("permission-probe"));
    // Privileged test processes may bypass read-only directory mode.
    if probe.is_ok() {
        drop(probe);
        fs::set_permissions(&locked, original_permissions).unwrap();
        fs::remove_dir_all(root).unwrap();
        return;
    }
    let result = source.apply(&git, &candidate, &run);
    fs::set_permissions(&locked, original_permissions).unwrap();
    assert!(result.unwrap_err().contains("original files restored"));
    assert_eq!(fs::read(project.join("a.txt")).unwrap(), b"old a");
    assert_eq!(fs::read(locked.join("b.txt")).unwrap(), b"old b");
    let journal = run.join("folder-apply");
    assert_eq!(fs::read(journal.join("backup/a.txt")).unwrap(), b"old a");
    assert_eq!(fs::read(journal.join("backup/z/b.txt")).unwrap(), b"old b");
    assert!(journal.join("ROLLED_BACK").is_file());
    assert!(!journal.join("COMPLETED").exists());
    assert!(
        source
            .apply(&git, &candidate, &run)
            .unwrap_err()
            .contains("receipt already exists")
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn applying_a_folder_candidate_preserves_backups_for_modified_and_deleted_files() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::write(project.join("changed.txt"), "old").unwrap();
    std::fs::write(project.join("deleted.txt"), "keep in backup").unwrap();
    let workspace = folder::prepare(&project, &root.join("private")).unwrap();
    let git = agentconductor::git::Repository::open(&workspace).unwrap();
    let source = folder::load(&workspace).unwrap().unwrap();
    std::fs::write(workspace.join("changed.txt"), "new").unwrap();
    std::fs::remove_file(workspace.join("deleted.txt")).unwrap();
    let candidate = git
        .snapshot(
            &source.base,
            &["changed.txt".into(), "deleted.txt".into()],
            &root.join("index"),
        )
        .unwrap();
    let run = root.join("run");
    std::fs::create_dir(&run).unwrap();
    source.apply(&git, &candidate, &run).unwrap();
    assert_eq!(std::fs::read(project.join("changed.txt")).unwrap(), b"new");
    assert!(!project.join("deleted.txt").exists());
    assert_eq!(
        std::fs::read(run.join("folder-apply/backup/deleted.txt")).unwrap(),
        b"keep in backup"
    );
    assert!(run.join("folder-apply/COMPLETED").is_file());
    assert!(source.apply(&git, &candidate, &run).is_err());
    std::fs::remove_dir_all(root).unwrap();
}
