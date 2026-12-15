use super::*;

#[tokio::test]
async fn shared_folder_run_keeps_nested_target_sources() {
    folder_run_keeps_nested_target_sources("shared").await;
}

#[tokio::test]
async fn worktree_folder_run_keeps_nested_target_sources() {
    folder_run_keeps_nested_target_sources("worktree").await;
}

async fn folder_run_keeps_nested_target_sources(mode: &str) {
    let (root, mut plan) = support::setup(mode);
    let project = root.join("repo");
    let package = "src/main/java/com/example/control/target";
    let existing = format!("{package}/Existing.java");
    let added = format!("{package}/New.java");
    std::fs::remove_dir_all(project.join(".git")).unwrap();
    std::fs::create_dir_all(project.join(package)).unwrap();
    std::fs::create_dir(project.join("target")).unwrap();
    std::fs::write(project.join("pom.xml"), b"<project/>").unwrap();
    std::fs::create_dir_all(project.join("module/target")).unwrap();
    std::fs::write(project.join("module/pom.xml"), b"<project/>").unwrap();
    std::fs::write(project.join("module/target/build.bin"), b"module output").unwrap();
    std::fs::create_dir_all(project.join("rust-module/target")).unwrap();
    std::fs::write(
        project.join("rust-module/Cargo.toml"),
        b"[package]\nname = \"fixture\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(project.join("rust-module/target/build.bin"), b"Rust output").unwrap();
    std::fs::write(project.join(&existing), b"class Existing {}\n").unwrap();
    std::fs::write(project.join("target/build.bin"), b"output").unwrap();
    std::fs::write(project.join(package).join(".env.local"), b"secret").unwrap();

    for task in &mut plan.tasks {
        task.test_command = vec!["git".into(), "diff".into(), "--check".into()];
    }
    plan.tasks[0].prompt = added.clone();
    plan.tasks[0].paths = vec![package.into()];
    let snapshot = folder::scan(&project).unwrap();
    assert!(snapshot.contains_key(&existing));
    assert!(!snapshot.contains_key("target/build.bin"));
    assert!(!snapshot.contains_key("module/target/build.bin"));
    assert!(!snapshot.contains_key("rust-module/target/build.bin"));
    assert!(!snapshot.contains_key(&format!("{package}/.env.local")));

    let run = root.join("run");
    let report = workflow::run(plan, &project, &run, 10).await.unwrap();
    assert_eq!(report.state, "waiting_approval", "{:?}", report.error);
    let candidate = report.candidate.unwrap();
    assert!(candidate.changed.contains(&added));
    assert!(
        candidate
            .changed
            .iter()
            .all(|path| !path.ends_with("build.bin"))
    );
    workflow::approve(&run, &candidate.commit).unwrap();
    workflow::merge(&run).unwrap();
    // A worktree checkout follows the operator's Git line ending configuration.
    let applied = std::fs::read_to_string(project.join(&added)).unwrap();
    assert_eq!(applied.replace("\r\n", "\n"), "implemented\n");
    assert_eq!(
        std::fs::read(project.join("target/build.bin")).unwrap(),
        b"output"
    );
    assert!(!project.join(".git").exists());
    let history = folder::history_directory(&project).unwrap();
    if history.is_dir() {
        std::fs::remove_dir_all(history).unwrap();
    }
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn plain_folder_can_use_target_at_its_root() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    let project = root.join("project");
    std::fs::create_dir_all(project.join("target")).unwrap();
    std::fs::write(project.join("target/source.txt"), b"source").unwrap();
    std::fs::create_dir(project.join("cargo-module")).unwrap();
    std::fs::write(project.join("cargo-module/Cargo.toml"), b"[package]").unwrap();
    std::fs::write(project.join("cargo-module/target"), b"ordinary file").unwrap();
    for (directory, manifest) in [
        ("python-module", "pyproject.toml"),
        ("gradle-module", "build.gradle"),
    ] {
        let module = project.join(directory);
        std::fs::create_dir_all(module.join("target")).unwrap();
        std::fs::write(module.join(manifest), b"").unwrap();
        std::fs::write(module.join("target/source.txt"), b"source").unwrap();
    }
    let workspace = folder::prepare(&project, &root.join("private")).unwrap();
    let source = folder::load(&workspace).unwrap().unwrap();
    assert!(source.files.contains_key("target/source.txt"));
    assert!(source.files.contains_key("cargo-module/target"));
    assert!(source.files.contains_key("python-module/target/source.txt"));
    assert!(source.files.contains_key("gradle-module/target/source.txt"));
    assert!(source.safe_path("cargo-module/target").unwrap().is_file());
    assert!(source.safe_path("target/source.txt").unwrap().is_file());
    std::fs::remove_dir_all(root).unwrap();
}
