use super::*;
use serde_json::json;

#[test]
fn paused_or_unprepared_phase_never_starts_or_advances_work() {
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "ac-phase-flow-{}",
        crate::native_guard::session_id().unwrap()
    ));
    let startup = Startup::open(&root, &std::env::current_exe().unwrap()).unwrap();
    let mut saved: Saved = read(&root.join("startup.json")).unwrap();
    assert!(
        startup
            .observe_phase(&saved, &json!({"state":"running"}))
            .unwrap()
            .is_none()
    );
    assert!(
        startup
            .observe_phase(&saved, &json!({"state":"completed"}))
            .unwrap()
            .is_none()
    );
    startup.continue_unchanged_phase(&mut saved).unwrap();
    assert!(startup.apply_phase(&mut saved, None).unwrap().is_none());
    fs::write(root.join("phase-chain.stop"), "{}").unwrap();
    assert!(
        startup
            .observe_phase(&saved, &json!({"state":"completed"}))
            .unwrap()
            .is_none()
    );
    startup.continue_unchanged_phase(&mut saved).unwrap();
    assert!(
        startup
            .apply_phase(&mut saved, Some(PhaseAdvance::Finished))
            .unwrap()
            .is_none()
    );
    assert!(saved.proposal.is_none());
    assert!(saved.last_run.is_none());
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn only_a_phase_after_the_first_requires_outcome_based_replanning() {
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "ac-phase-index-{}",
        crate::native_guard::session_id().unwrap()
    ));
    let startup =
        Startup::open(&root.join("workspace"), &std::env::current_exe().unwrap()).unwrap();
    let goal = root.join("goal");
    fs::create_dir_all(goal.join("plan")).unwrap();
    fs::write(
        goal.join("plan/plan.json"),
        json!({
            "phases":[{"id":"first"},{"id":"second"}]
        })
        .to_string(),
    )
    .unwrap();
    assert!(!startup.phase_requires_replan(&goal, "first").unwrap());
    assert!(startup.phase_requires_replan(&goal, "second").unwrap());
    assert!(!startup.phase_requires_replan(&goal, "missing").unwrap());
    fs::write(goal.join("plan/plan.json"), "invalid").unwrap();
    assert!(startup.phase_requires_replan(&goal, "second").is_err());
    drop(startup);
    fs::remove_dir_all(root).unwrap();
}
