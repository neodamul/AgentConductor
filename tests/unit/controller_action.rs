//! The native broker translates typed operator intents into explicit CLI arguments.
use super::*;
use serde_json::json;

fn report(state: &str) -> Report {
    serde_json::from_value(json!({
        "schema_version":1,"state":state,"repo":"fixture","base":"base","branch":"main",
        "plan":{"goal":"Fixture","agents":[{"id":"one","executable":"fixture","args":[]}],"tasks":[]},
        "tasks":[],"tests":[],"verification_cwd":"fixture",
        "candidate":{"commit":"exact","tree":"tree","changed":["a.txt"]}
    })).unwrap()
}

#[test]
fn actionable_ui_packets_preserve_exact_arguments_including_spaces() {
    let denied = report("waiting_approval");
    for (packet, label, expected) in [
        (
            json!({"kind":"quota","agent":"one"}),
            "quota",
            vec!["quota-refresh", "one"],
        ),
        (
            json!({"kind":"approve","sha":"exact"}),
            "approve",
            vec!["approve", "exact"],
        ),
        (
            json!({"kind":"reject","reason":"needs tests"}),
            "reject",
            vec!["reject", "needs tests"],
        ),
        (
            json!({"kind":"revise","task":"test","feedback":"keep Unicode 한글"}),
            "revise",
            vec!["revise", "test", "keep Unicode 한글"],
        ),
        (
            json!({"kind":"reassign","task":"test","agent":"next","model":"vendor/model"}),
            "reassign",
            vec!["reassign", "test", "next", "vendor/model"],
        ),
        (
            json!({"kind":"reassign","task":"test","agent":"next"}),
            "reassign",
            vec!["reassign", "test", "next"],
        ),
        (
            json!({"kind":"model","task":"test","model":"m","register":true}),
            "model",
            vec!["session-model", "test", "m", "--register"],
        ),
        (
            json!({"kind":"model","task":"test","model":"m"}),
            "model",
            vec!["session-model", "test", "m"],
        ),
        (
            json!({"kind":"effort","task":"test","effort":"high"}),
            "effort",
            vec!["session-effort", "test", "high"],
        ),
        (
            json!({"kind":"effort","task":"test"}),
            "effort",
            vec!["session-effort", "test", "default"],
        ),
        (
            json!({"kind":"schedule","task":"test","at":"2026-12-09T08:00:00+09:00"}),
            "schedule",
            vec!["schedule", "test", "2026-12-09T08:00:00+09:00"],
        ),
        (
            json!({"kind":"tool_approve","sha":"a"}),
            "tool_approve",
            vec!["tool-approve", "a"],
        ),
        (
            json!({"kind":"tool_reject","sha":"b"}),
            "tool_reject",
            vec!["tool-reject", "b"],
        ),
        (
            json!({"kind":"tool_refresh","sha":"c"}),
            "tool_refresh",
            vec!["tool-refresh", "c"],
        ),
        (json!({"kind":"recover"}), "recover", vec!["recover"]),
        (
            json!({"kind":"coordinator_request","message":"Check tests"}),
            "coordinator_request",
            vec!["coordinator-request", "Check tests"],
        ),
    ] {
        let action: Action = serde_json::from_value(packet).unwrap();
        assert_eq!(action.label(), label);
        assert_eq!(
            action.args(&denied, Path::new("fixture")).unwrap(),
            expected
        );
    }
}

#[test]
fn merge_requires_matching_approval_and_blocked_actions_cannot_reach_spawn() {
    let dir = Path::new("fixture");
    for (state, sha, success) in [
        ("waiting_approval", "exact", false),
        ("approved", "stale", false),
        ("approved", "exact", true),
    ] {
        let action = Action::Merge { sha: sha.into() };
        assert_eq!(action.label(), "merge");
        match action.args(&report(state), dir) {
            Ok(args) => {
                assert!(success);
                assert_eq!(args, ["merge"]);
            }
            Err(error) => {
                assert!(!success);
                assert_eq!(
                    error,
                    crate::ui::messages::text("native.merge_requires_the_exact_approved_candidate")
                );
            }
        }
    }
    let quota = Action::Quota {
        agent: "unregistered".into(),
    };
    assert!(quota.args(&report("ready"), dir).is_err());
    let stop = Action::Stop {
        reason: "Operator stop".into(),
    };
    assert_eq!(stop.label(), "stop");
    assert_eq!(
        stop.args(&report("running"), dir).unwrap_err(),
        crate::ui::messages::text("native.stop_is_handled_directly")
    );

    let resume = Action::Resume {};
    assert_eq!(resume.label(), "resume");
    let mut failed = report("failed");
    assert_eq!(resume.args(&failed, dir).unwrap(), ["resume-due"]);
    failed.error = Some("out-of-scope change: protected.txt".into());
    assert_eq!(
        resume.args(&failed, dir).unwrap_err(),
        crate::ui::messages::text("native.scope_failure_use_recovery")
    );
}
