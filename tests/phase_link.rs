#![cfg(unix)]
//! DD-62: a phase run moves its task files to verification when tests pass and to
//! completed after the human-approved merge.
use agentconductor::{phases, slug_progress::progress};
use std::{path::Path, process::Command};
#[path = "support/workflow.rs"]
mod support;

fn cli(args: &[&std::ffi::OsStr]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_agentconductor"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn run_and_merge_advance_the_phase_tree() {
    let (root, plan) = support::setup("shared");
    let slug = root.join("slug");
    let specs: Vec<_> = plan
        .tasks
        .iter()
        .map(|t| {
            let mut t = t.clone();
            t.id = t.id.trim_end_matches(".txt").into();
            t
        })
        .collect();
    phases::write(
        &slug,
        "# Analysis\n",
        &[phases::PhaseSpec {
            id: "01-core".into(),
            name: "core".into(),
            tasks: specs,
        }],
    )
    .unwrap();
    let run_plan = phases::run_plan(&slug, "01-core", &plan).unwrap();
    let file = root.join("phase-plan.json");
    std::fs::write(&file, serde_json::to_vec(&run_plan).unwrap()).unwrap();
    let digest = serde_json::from_slice::<serde_json::Value>(
        &cli(&["validate".as_ref(), file.as_os_str()]).stdout,
    )
    .unwrap()["plan_digest"]
        .as_str()
        .unwrap()
        .to_string();
    let run = root.join("run");
    let output = cli(&[
        "run".as_ref(),
        file.as_os_str(),
        root.join("repo").as_os_str(),
        run.as_os_str(),
        digest.as_ref(),
        "--phase".as_ref(),
        slug.as_os_str(),
        "01-core".as_ref(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        progress(&slug)["phases"][0]["stage"],
        "verification",
        "tests passed → verification"
    );
    let report = agentconductor::workflow::load(&run).unwrap();
    let sha = report.candidate.unwrap().commit;
    assert!(
        cli(&["approve".as_ref(), run.as_os_str(), sha.as_ref()])
            .status
            .success()
    );
    let merged = cli(&["merge".as_ref(), run.as_os_str()]);
    assert!(
        merged.status.success(),
        "{}",
        String::from_utf8_lossy(&merged.stderr)
    );
    let state = progress(&slug);
    assert_eq!(state["stage"], "completed", "{state}");
    assert!(state["mismatches"].as_array().unwrap().is_empty());
    assert!(!Path::new(&slug.join("verification/01-core/one.md")).exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn phase_lookup_rebinds_relocated_goal_folders_and_keeps_a_bounded_description() {
    use agentconductor::workflow;
    use std::fs;

    let (root, plan) = support::setup("shared");
    let project = root.join("repo");
    for (run_name, goal, nested) in [
        ("run-direct", "goal-direct", false),
        ("run-nested", "goal-nested", true),
    ] {
        let old = project.join(".agentconductor").join(goal);
        let new = if nested {
            project.join("team").join(goal)
        } else {
            project.join(goal)
        };
        let run = root.join(run_name);
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        fs::create_dir_all(new.parent().unwrap()).unwrap();
        fs::create_dir(&run).unwrap();
        let mut task = plan.tasks[0].clone();
        task.id = "work".into();
        phases::write(
            &old,
            "Analysis",
            &[phases::PhaseSpec {
                id: "01-review".into(),
                name: "Review".into(),
                tasks: vec![task],
            }],
        )
        .unwrap();
        workflow::link_phase_at_launch(&run, &old, "01-review").unwrap();
        fs::rename(&old, &new).unwrap();
        let spec = new.join("phase/01-review.md");
        fs::write(
            &spec,
            "# Phase\n\nTasks:\n- Verify sources\n- Check output\n",
        )
        .unwrap();
        let status = workflow::phase_status(&run).unwrap();
        assert_eq!(status["goal_root"], serde_json::json!(new));
        assert_eq!(status["phase"], "01-review");
        assert_eq!(status["description"], "Tasks: Verify sources, Check output");
        assert!(run.join("slug-phase.json").is_file());

        if nested {
            fs::write(spec, format!("# Phase\n\n{}", "한".repeat(205))).unwrap();
            assert_eq!(
                workflow::phase_status(&run).unwrap()["description"],
                format!("{}…", "한".repeat(200))
            );
        }
    }
    fs::remove_dir_all(root).unwrap();
}
