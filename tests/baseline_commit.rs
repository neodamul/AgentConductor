#![cfg(unix)]
//! R-42 / DD-50 / QAS-34: an unclean repository is explained and committed only on choice.
use agentconductor::{git::Repository, ui::setup::Startup};
use std::path::Path;
#[path = "support/workflow.rs"]
mod support;

const HTML: &str = include_str!("../src/ui/startup.html");
const EN: &str = include_str!("../src/ui/messages/en.json");

/// Text the dialog shows: literal markup or an English catalog message bound by data-i18n.
fn shows(dialog: &str, text: &str) -> bool {
    let catalog: serde_json::Value = serde_json::from_str(EN).unwrap();
    dialog.contains(text)
        || catalog.as_object().unwrap().iter().any(|(id, value)| {
            value.as_str().is_some_and(|v| v.contains(text))
                && dialog.contains(&format!("\"{id}\""))
        })
}

fn snapshot(startup: &Startup) -> serde_json::Value {
    startup.dispatch(br#"{"kind":"snapshot"}"#).unwrap()
}
fn mutate(startup: &Startup, mut packet: serde_json::Value) -> Result<serde_json::Value, String> {
    packet["revision"] = snapshot(startup)["revision"].clone();
    startup.dispatch(packet.to_string().as_bytes())
}

#[test]
fn dialog_explains_and_offers_commit_or_stop() {
    let dialog = &HTML[HTML
        .find("<dialog id=\"start-baseline\"")
        .expect("baseline dialog")..];
    let dialog = &dialog[..dialog.find("</dialog>").unwrap()];
    for text in ["start-baseline-files", "Commit and continue", "Stop"] {
        assert!(shows(dialog, text), "missing {text}");
    }
}

#[test]
fn unclean_repository_is_listed_and_committed_only_when_chosen() {
    let (root, plan) = support::setup("shared");
    let repo = root.join("repo");
    let startup = Startup::open(
        &root.join("desktop"),
        Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    mutate(&startup, serde_json::json!({"kind":"save","config":{"profiles":plan.agents,"repository":repo,"goal":"Add the export feature\nwith details","coordinator":"mock","workspace_mode":"shared"}})).unwrap();
    std::fs::write(repo.join("base.txt"), "work in progress\n").unwrap();
    std::fs::write(repo.join("new.txt"), "untracked\n").unwrap();
    let git = Repository::open(&repo).unwrap();
    let before = git.head().unwrap();

    let status = startup.dispatch(br#"{"kind":"baseline_status"}"#).unwrap();
    assert_eq!(status["clean"], false);
    let changes = status["changes"].to_string();
    assert!(
        changes.contains("base.txt") && changes.contains("new.txt"),
        "{changes}"
    );
    // Stop: nothing changes, planning stays refused.
    assert!(
        mutate(&startup, serde_json::json!({"kind":"draft"}))
            .unwrap_err()
            .contains("clean")
    );
    assert_eq!(git.head().unwrap(), before);

    assert!(
        startup
            .dispatch(br#"{"kind":"commit_baseline","revision":"stale"}"#)
            .is_err()
    );
    assert_eq!(git.head().unwrap(), before);
    let committed = mutate(&startup, serde_json::json!({"kind":"commit_baseline"})).unwrap();
    let head = git.head().unwrap();
    assert_ne!(head, before);
    assert_eq!(committed["head"], head.as_str());
    git.clean().unwrap();
    let message = String::from_utf8(git.command(&["log", "-1", "--format=%s"]).unwrap()).unwrap();
    assert_eq!(
        message.trim(),
        "AgentConductor baseline: Add the export feature"
    );
    let files =
        String::from_utf8(git.command(&["show", "--name-only", "--format="]).unwrap()).unwrap();
    assert!(files.contains("base.txt") && files.contains("new.txt"));
    assert_eq!(
        startup.dispatch(br#"{"kind":"baseline_status"}"#).unwrap()["clean"],
        true
    );
    assert_eq!(
        mutate(&startup, serde_json::json!({"kind":"commit_baseline"})).unwrap()["committed"],
        false
    );

    mutate(&startup, serde_json::json!({"kind":"draft"})).unwrap();
    assert_eq!(
        snapshot(&startup)["proposal"]["repository_base"],
        head.as_str()
    );
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn os_metadata_files_are_ignored_locally_without_a_commit() {
    let dialog = &HTML[HTML.find("<dialog id=\"start-baseline\"").unwrap()..];
    let dialog = &dialog[..dialog.find("</dialog>").unwrap()];
    assert!(shows(dialog, "Ignore and continue") && shows(dialog, "core.excludesFile"));

    let (root, plan) = support::setup("shared");
    let repo = root.join("repo");
    let startup = Startup::open(
        &root.join("desktop"),
        Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    mutate(&startup, serde_json::json!({"kind":"save","config":{"profiles":plan.agents,"repository":repo,"goal":"Feature","coordinator":"mock","workspace_mode":"shared"}})).unwrap();
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(repo.join(".DS_Store"), "finder").unwrap();
    std::fs::write(repo.join("src/.DS_Store"), "finder").unwrap();
    std::fs::write(repo.join("._notes"), "appledouble").unwrap();
    std::fs::write(repo.join("real.txt"), "work").unwrap();
    let git = Repository::open(&repo).unwrap();
    let before = git.head().unwrap();

    let status = startup.dispatch(br#"{"kind":"baseline_status"}"#).unwrap();
    assert_eq!(status["os_files"].as_array().unwrap().len(), 3, "{status}");
    assert!(
        startup
            .dispatch(br#"{"kind":"ignore_os_files","revision":"stale"}"#)
            .is_err()
    );
    let ignored = mutate(&startup, serde_json::json!({"kind":"ignore_os_files"})).unwrap();
    assert_eq!(
        ignored["status"]["clean"], false,
        "real.txt still needs a decision"
    );
    assert_eq!(ignored["status"]["changes"].as_array().unwrap().len(), 1);
    assert!(ignored["status"]["os_files"].as_array().unwrap().is_empty());
    let exclude = String::from_utf8(
        git.command(&["rev-parse", "--git-path", "info/exclude"])
            .unwrap(),
    )
    .unwrap();
    let exclude = repo.join(exclude.trim());
    let text = std::fs::read_to_string(&exclude).unwrap();
    assert_eq!(text.lines().filter(|l| *l == ".DS_Store").count(), 1);
    assert_eq!(text.lines().filter(|l| *l == "._*").count(), 1);
    // Idempotent: a second call adds nothing.
    mutate(&startup, serde_json::json!({"kind":"ignore_os_files"})).unwrap();
    assert_eq!(std::fs::read_to_string(&exclude).unwrap(), text);
    assert_eq!(git.head().unwrap(), before, "ignoring never commits");
    std::fs::remove_file(repo.join("real.txt")).unwrap();
    assert_eq!(
        startup.dispatch(br#"{"kind":"baseline_status"}"#).unwrap()["clean"],
        true
    );
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn planning_baseline_error_names_the_changed_files() {
    let (root, plan) = support::setup("shared");
    let repo = root.join("repo");
    let startup = Startup::open(
        &root.join("desktop"),
        Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    mutate(
        &startup,
        serde_json::json!({"kind":"save","config":{
            "profiles":plan.agents,"repository":repo,"goal":"Baseline diagnostics",
            "coordinator":"mock","workspace_mode":"shared"
        }}),
    )
    .unwrap();
    let git = Repository::open(&repo).unwrap();
    let head = git.head().unwrap();
    let changes = [
        ".codex/config.toml",
        ".claude/설정.json",
        ".opencode/local config.json",
    ];
    for path in changes {
        let file = repo.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "AC_TEST_PRIVATE_VALUE").unwrap();
    }
    std::fs::write(repo.join("base.txt"), "modified\n").unwrap();
    git.command(&["add", "--", "base.txt", ".codex/config.toml"])
        .unwrap();
    let index = git.command(&["diff", "--cached", "--name-only"]).unwrap();

    for kind in ["prepare", "draft"] {
        let error = mutate(&startup, serde_json::json!({"kind":kind})).unwrap_err();
        for path in [changes[0], "base.txt"] {
            assert!(error.contains(path), "{kind} did not name {path}: {error}");
        }
        for path in &changes[1..] {
            assert!(!error.contains(path), "{kind} reported untracked {path}");
        }
        assert!(!error.contains("AC_TEST_PRIVATE_VALUE"));
    }
    assert_eq!(git.head().unwrap(), head);
    assert_eq!(
        git.command(&["diff", "--cached", "--name-only"]).unwrap(),
        index
    );
    let status = startup.dispatch(br#"{"kind":"baseline_status"}"#).unwrap();
    assert_eq!(status["total"], 2);
    assert!(
        mutate(&startup, serde_json::json!({"kind":"commit_baseline"})).unwrap()["committed"]
            == true
    );
    let paths = git.text(&["show", "--name-only", "--format="]).unwrap();
    assert!(paths.contains(changes[0]) && paths.contains("base.txt"));
    for path in &changes[1..] {
        assert!(!paths.contains(path));
        assert!(repo.join(path).is_file());
    }
    assert_eq!(
        startup.dispatch(br#"{"kind":"baseline_status"}"#).unwrap()["clean"],
        true
    );
    drop(startup);
    std::fs::remove_dir_all(root).unwrap();
}
