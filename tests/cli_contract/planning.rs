use super::*;
use agentconductor::{plan::Plan, workflow};
use serde_json::json;

#[test]
fn cli_plan_keeps_inputs_and_rejects_invalid_files_before_starting_a_worker() {
    let (root, mut template) = support::setup("shared");
    let repo = root.join("repo");
    template.agents[0].args = vec!["plan-roles".into()];
    template.agents[0].permission_mode = "read_only".into();
    let profiles = root.join("profiles.json");
    fs::write(&profiles, serde_json::to_vec(&template.agents).unwrap()).unwrap();
    let roles = root.join("roles.json");
    fs::write(
        &roles,
        json!({"development":["mock"],"testing":["mock"],"documentation":["mock"]}).to_string(),
    )
    .unwrap();
    let reference = root.join("reference.md");
    fs::write(&reference, "Review the three independent files.\n").unwrap();
    let context = root.join("sources.md");
    fs::write(&context, "Read-only reference supplied by the operator.\n").unwrap();
    let rules = root.join("rules.md");
    fs::write(&rules, "Keep each task independently verifiable.\n").unwrap();

    let rejected = root.join("rejected");
    for (flag, file, message) in [
        ("--from", &context, "plan document exceeds 64 KiB"),
        ("--rules", &root.join("absent"), "plan rules unavailable"),
    ] {
        let original = fs::read(&context).unwrap();
        if flag == "--from" {
            fs::write(file, vec![b'x'; 65_537]).unwrap();
        }
        let result = bin()
            .args([
                "plan",
                path(&profiles),
                "mock",
                path(&repo),
                path(&rejected),
                "Create files",
                flag,
                path(file),
            ])
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(message));
        assert!(!rejected.exists());
        fs::write(&context, original).unwrap();
    }

    let planning = root.join("planning");
    let output = json_call(&[
        "plan",
        path(&profiles),
        "mock",
        path(&repo),
        path(&planning),
        "Create files",
        path(&roles),
        "--from",
        path(&reference),
        "--context",
        path(&context),
        "--rules",
        path(&rules),
    ]);
    let plan_file = planning.join("plan.json");
    assert_eq!(output["plan"], json!(plan_file));
    let plan: Plan = serde_json::from_slice(&fs::read(&plan_file).unwrap()).unwrap();
    assert_eq!(plan.goal, "Create files");
    assert_eq!(
        plan.tasks
            .iter()
            .map(|task| task.role.as_deref())
            .collect::<Vec<_>>(),
        [Some("development"), Some("testing"), Some("documentation")]
    );
    assert_eq!(
        json_call(&["validate", path(&plan_file)])["plan_digest"],
        output["plan_digest"]
    );
    for (input, output) in [
        (reference, "source-plan.md"),
        (context, "source-context.md"),
    ] {
        assert_eq!(
            fs::read(input).unwrap(),
            fs::read(planning.join(output)).unwrap()
        );
    }
    assert_eq!(fs::read(repo.join("base.txt")).unwrap(), b"base\n");
    assert!(!repo.join("one.txt").exists());
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn broker_rejects_unknown_and_stale_requests_and_forwards_reviewed_feedback() {
    let (root, plan) = support::setup("shared");
    let run = root.join("run");
    let report = workflow::run(plan, &root.join("repo"), &run, 5)
        .await
        .unwrap();
    let revision = workflow::revision(&report).unwrap();
    for (rev, operation) in [(revision.as_str(), "resume"), ("stale", "revise")] {
        let output = bin()
            .args([
                "ui-action",
                path(&run),
                rev,
                operation,
                "one.txt",
                "Review edge cases",
            ])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert_eq!(
            workflow::revision(&workflow::load(&run).unwrap()).unwrap(),
            revision
        );
    }
    let revised = json_call(&[
        "ui-action",
        path(&run),
        &revision,
        "revise",
        "one.txt",
        "Review edge cases",
    ]);
    assert_eq!(revised["tasks"][0]["feedback"], "Review edge cases");
    assert!(revised["candidate"].is_null());
    assert_eq!(revised["tasks"][1]["feedback"], Value::Null);
    fs::remove_dir_all(root).unwrap();
}
