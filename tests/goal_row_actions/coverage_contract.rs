use super::*;

#[test]
fn usage_aggregates_attempts_by_phase_without_changing_the_current_goal() {
    use agentconductor::{
        protocol::{Event, EventKind},
        state::Store,
        workflow,
    };

    let mut f = Fixture::new();
    let request = json!({"kind":"goal_usage","slug":"first_goal"});
    assert_eq!(f.call(request.clone()).unwrap()["tasks"], json!([]));
    let first = f.report("completed");
    let second = f.root.join("workspace/run-second");
    fs::create_dir(&second).unwrap();
    for (run, phase) in [(&first, "phase-1"), (&second, "phase-2")] {
        let mut report: Value =
            serde_json::from_slice(&fs::read(first.join("report.json")).unwrap()).unwrap();
        report["plan"]["tasks"] = json!([
            {"id":"work","agent":"mock","prompt":"\n  Process input\nOther details","paths":["a.txt"],"test_command":["test"]},
            {"id":"missing","agent":"mock","prompt":"","paths":["b.txt"],"test_command":["test"]}
        ]);
        fs::write(
            run.join("report.json"),
            serde_json::to_vec(&report).unwrap(),
        )
        .unwrap();
        Store::open(run.join("state.sqlite"))
            .unwrap()
            .record("workflow", &report, "fixture")
            .unwrap();
        workflow::link_phase_at_launch(run, &f.folder(), phase).unwrap();
    }

    let usage = |seq, kind, input, output| Event {
        seq,
        raw_offset: 0,
        session_id: None,
        kind,
        payload: json!({"usage":{"input_tokens":input,"output_tokens":output}}),
    };
    let mut store = Store::open(first.join("state.sqlite")).unwrap();
    store
        .append_task_events(
            "work",
            1,
            &[
                usage(1, EventKind::Usage, 999, 999),
                usage(2, EventKind::Result, 10, 1),
                usage(3, EventKind::Result, 20, 2),
            ],
        )
        .unwrap();
    store
        .append_task_events(
            "work",
            2,
            &[
                usage(1, EventKind::Usage, 30, 3),
                usage(2, EventKind::Usage, 40, 4),
            ],
        )
        .unwrap();
    f.edit_saved(|s| s["last_run"] = json!(second));
    let before = f.snapshot()["config"].clone();
    let result = f.call(request).unwrap();
    assert_eq!(result["goal"], "First goal");
    let mut tasks = result["tasks"].as_array().unwrap().clone();
    tasks.sort_by_key(|task| (task["phase"].to_string(), task["id"].to_string()));
    assert_eq!(
        tasks,
        json!([
            {"phase":"phase-1","id":"missing","title":"missing","agent":"mock","input":null,"output":null},
            {"phase":"phase-1","id":"work","title":"Process input","agent":"mock","input":70,"output":7},
            {"phase":"phase-2","id":"missing","title":"missing","agent":"mock","input":null,"output":null},
            {"phase":"phase-2","id":"work","title":"Process input","agent":"mock","input":null,"output":null}
        ])
        .as_array()
        .unwrap()
        .as_slice()
    );
    assert_eq!(f.snapshot()["config"], before);
}

#[test]
fn planning_goal_deletion_requests_cancellation_and_keeps_the_folder() {
    let mut f = Fixture::new();
    // A committed HEAD keeps this planning cancellation fixture independent
    // of the background probe for folders without a readable Git HEAD.
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(f.root.join("project"))
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    git(&["init", "-b", "main"]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "--allow-empty",
        "-m",
        "fixture",
    ]);
    let plan = f.root.join("workspace/plan-current");
    fs::create_dir(&plan).unwrap();
    let process = f.root.join("workspace/coordinator-ui-planning/process");
    fs::create_dir_all(&process).unwrap();
    let owner = serde_json::json!({"coordinator_pid":std::process::id(),"pid":std::process::id(),"process_group":std::process::id(),"phase":"running","exit_code":null,"termination_signal":null,"stopped":false,"timed_out":false});
    fs::write(
        process.join("owner.json"),
        serde_json::to_vec(&owner).unwrap(),
    )
    .unwrap();
    let run = f.root.join("workspace/run-planned");
    f.edit_saved(|s| {
        s["job"] = json!({"id":"planning","operation":"plan","started_ms":0});
        s["proposal"] = json!({"directory":plan,"repository_base":"base","run":run,"phase":"planning","slug":"first_goal"});
    });
    let answer = f.mutate(f.delete()).unwrap();
    assert_eq!(answer["stopping"], true);
    assert_eq!(answer["deleted"], false);
    assert!(plan.with_extension("stop.request").exists());
    assert!(f.folder().exists());
}
