use super::*;

#[test]
fn tampered_external_history_binding_is_rejected_without_touching_project_files() {
    let (root, _) = support::setup("shared");
    let project = root.join("repo");
    std::fs::remove_dir_all(project.join(".git")).unwrap();
    let planned = folder::repository(&project, &root.join("planning")).unwrap();
    let activated = folder::activate(&planned, &project).unwrap();
    assert!(activated.is_external());
    let history = folder::history_directory(&project).unwrap();
    let binding = history.join("binding.json");
    let original = std::fs::read(&binding).unwrap();
    let project_before = std::fs::read(project.join("base.txt")).unwrap();

    for bad in [
        b"{invalid".to_vec(),
        br#"{"schema":2,"project":"/wrong"}"#.to_vec(),
        vec![b"x"[0]; 8193],
    ] {
        std::fs::write(&binding, bad).unwrap();
        assert!(Repository::open(&project).is_err());
        assert_eq!(
            std::fs::read(project.join("base.txt")).unwrap(),
            project_before
        );
        assert!(!project.join(".git").exists());
    }
    std::fs::write(&binding, original).unwrap();
    assert!(Repository::open(&project).unwrap().is_external());
    std::fs::remove_dir_all(history).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}
