//! GitHub #1343: a lesson the coordinator promotes reaches every workspace; others stay in their workspace.
use agentconductor::{state::Store, workflow::step_lessons};

fn run(dir: &std::path::Path) -> Store {
    std::fs::create_dir_all(dir).unwrap();
    Store::open(dir.join("state.sqlite")).unwrap()
}

#[test]
fn promoted_lessons_reach_every_workspace() {
    let root = std::env::temp_dir().join(format!(
        "ac-app-lessons-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    let home = root.join("home");
    std::fs::create_dir_all(&home).unwrap();
    // SAFETY: this test binary has a single test, so no other thread reads the environment meanwhile.
    unsafe { std::env::set_var("HOME", &home) };
    let (a, b) = (root.join("a"), root.join("b"));
    for workspace in [&a, &b] {
        std::fs::create_dir_all(workspace).unwrap();
        std::fs::write(workspace.join("startup.json"), "{}").unwrap();
    }
    let mut store = run(&a.join("run"));
    step_lessons::note_scoped(
        &a.join("run"),
        &mut store,
        "t",
        "rg missing",
        "use grep -R",
        true,
    )
    .unwrap();
    step_lessons::note(
        &a.join("run"),
        &mut store,
        "t",
        "goal detail",
        "keep README short",
    )
    .unwrap();
    run(&b.join("run"));
    let other = step_lessons::prompt_section(&b.join("run"));
    assert!(
        other.contains("[all workspaces · t] rg missing => use grep -R"),
        "{other}"
    );
    assert!(
        !other.contains("keep README short"),
        "workspace lessons stay in their workspace"
    );
    assert_eq!(
        step_lessons::prompt_section(&a.join("run"))
            .matches("use grep -R")
            .count(),
        1
    );

    // A run outside any workspace neither promotes nor reads promoted lessons.
    let loose = root.join("loose/run");
    let mut store = run(&loose);
    step_lessons::note_scoped(&loose, &mut store, "t", "x", "loose lesson", true).unwrap();
    assert!(
        !std::fs::read_to_string(home.join(".agentconductor/step-lessons.json"))
            .unwrap()
            .contains("loose lesson")
    );
    assert!(!step_lessons::prompt_section(&loose).contains("use grep -R"));

    let revision: agentconductor::coordinator::Revision =
        serde_json::from_str(r#"{"task":"t","feedback":"f","share_app_wide":true}"#).unwrap();
    assert!(revision.share_app_wide);
    let _ = std::fs::remove_dir_all(root); // Windows may still hold a handle
}
