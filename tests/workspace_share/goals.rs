use super::*;
use serde_json::{Value, json};
use std::fs;

fn register_goal(startup: &Startup, goal: &str, slug: &str) {
    mutate(startup, json!({"kind":"new_goal"})).unwrap();
    let mut config = snapshot(startup)["config"].clone();
    config["goal"] = goal.into();
    mutate(startup, json!({"kind":"save","config":config})).unwrap();
    mutate(startup, json!({"kind":"create_slug","slug":slug})).unwrap();
}

#[test]
fn a_bad_second_goal_archive_cannot_replace_the_first_goal_and_clean_export_imports_both() {
    let (root, plan) = support::setup("shared");
    let (other_root, _) = support::setup("shared");
    let source = root.join("repo").canonicalize().unwrap();
    let destination = other_root.join("repo").canonicalize().unwrap();
    let exe = Path::new(env!("CARGO_BIN_EXE_agentconductor"));
    let a = Startup::open(&root.join("sender"), exe).unwrap();
    let b = Startup::open(&other_root.join("receiver"), exe).unwrap();
    for (surface, project) in [(&a, &source), (&b, &destination)] {
        mutate(
            surface,
            json!({"kind":"save","config":{
                "name":"Team","goal":"Shared workspace","coordinator":"mock","profiles":plan.agents,
                "repository":project,"workspace_mode":"shared"
            }}),
        )
        .unwrap();
    }
    register_goal(&a, "Review source inputs", "first");
    register_goal(&a, "Validate output", "second");
    register_goal(&b, "Keep the previous goal", "first");
    fs::write(source.join("first/api-notes.md"), "shared notes").unwrap();
    fs::write(destination.join("first/local-notes.md"), "local notes").unwrap();
    let exported = root.join("exported");
    fs::create_dir(&exported).unwrap();
    mutate(&a, json!({"kind":"export_settings","folder":exported})).unwrap();

    let index = exported.join(FILE);
    let original = fs::read(&index).unwrap();
    let mut corrupt: Value = serde_json::from_slice(&original).unwrap();
    corrupt["slugs"][1]["progress"] = json!({"stage":"incorrect"});
    fs::write(&index, corrupt.to_string()).unwrap();
    let before = snapshot(&b)["config"].clone();
    let import = json!({"kind":"import_settings","folder":exported,"keep_verified":false});
    assert!(
        mutate(&b, import.clone())
            .unwrap_err()
            .contains("does not match the progress")
    );
    assert_eq!(snapshot(&b)["config"], before);
    assert!(destination.join("first/local-notes.md").is_file());
    assert!(!destination.join("first/api-notes.md").exists());
    assert!(!destination.join("second").exists());
    assert!(
        fs::read_dir(&destination)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .all(|name| !name.to_string_lossy().contains(".import-"))
    );

    fs::write(&index, original).unwrap();
    assert_eq!(mutate(&b, import).unwrap()["imported"], true);
    assert_eq!(
        fs::read(destination.join("first/api-notes.md")).unwrap(),
        b"shared notes"
    );
    assert!(destination.join("first.bak/local-notes.md").is_file());
    // GitHub #1320: the backup stays out of Git status like the Goal folder itself.
    let status = std::process::Command::new("git")
        .arg("-C")
        .arg(&destination)
        .args(["status", "--porcelain", "--untracked-files=all"])
        .output()
        .unwrap();
    let status = String::from_utf8(status.stdout).unwrap();
    assert!(!status.contains(".bak"), "{status}");
    assert!(destination.join("second").is_dir());
    let after = snapshot(&b)["config"].clone();
    // GitHub #1318: B's open Goal and its text stay local; "second" is listed, not opened.
    assert_eq!(after["active_slug"], "first");
    assert_eq!(after["goal"], "Keep the previous goal");
    assert_eq!(after["repository"], json!(destination));
    drop((a, b));
    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(other_root).unwrap();
}
