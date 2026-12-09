use agentconductor::workflow::blockers::blocking_findings;

#[test]
fn a_report_that_records_a_blocking_issue_is_found_and_non_blocking_notes_are_not() {
    // Shape of the real phase-01 verification report (2026-10-13).
    let report = "# 1페이즈 검증 보고서\n\n| 항목 | 판정 |\n| --- | --- |\n| resolveAll 공정성 | **실패 — 차단 이슈 1건** |\n\n\
**차단 이슈: 1건 (B-01).**\n\n## 5. 발견 사항\n\n### 차단\n\n- **B-01 사다리 공정성 미달.** `src/core/ladder.js:24-43`의 `generateLadder`는 편향됩니다.\n\n\
### 비차단\n\n- **N-01 골든 벡터 부재.**\n- **N-02 정수 시드 충돌.**\n\n## 6. 후속 조치\n\n- B-01 수정 후 재검증\n";
    let found = blocking_findings(report).expect("B-01 blocks");
    assert!(found.contains("B-01") && found.contains("src/core/ladder.js"));
    assert!(!found.contains("N-01") && !found.contains("재검증"));

    for clean in [
        "# Verification\n\n## Blocking issues\n\n- None\n\n## Non-blocking\n\n- small nit\n",
        "## 차단\n\n없음\n\n## 비차단\n\n- 표기 개선\n",
        "Blocking issues: 0\n",
        "# Report\n\nAll tests pass.\n",
    ] {
        assert_eq!(blocking_findings(clean), None, "{clean}");
    }
    assert_eq!(
        blocking_findings("Summary\n\nBlocking issues: 2 (see tracker)\n").as_deref(),
        Some("Blocking issues: 2 (see tracker)")
    );
    assert!(blocking_findings("## Blockers\n\n1. Race in scheduler\n").is_some());
}

#[path = "support/workflow.rs"]
mod support;

fn writer(root: &std::path::Path) -> String {
    let executable = root.join(if cfg!(windows) {
        "verification-writer.exe"
    } else {
        "verification-writer"
    });
    let result = std::process::Command::new("rustc")
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/support/verification_writer.rs"
        ))
        .arg("-o")
        .arg(&executable)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    executable.to_string_lossy().into()
}

#[tokio::test]
async fn blocking_finding_is_attributed_to_the_named_task_and_prevents_approval() {
    use agentconductor::workflow;
    use std::fs;

    let (root, mut plan) = support::setup("worktree");
    let project = root.join("repo");
    let run = root.join("run");
    let mut verifier = plan.agents[0].clone();
    verifier.id = "reporter".into();
    verifier.executable = writer(&root);
    verifier.args = vec![
        "verification.md".into(),
        "# Verification\n\n## Blocking issues\n\n- one.txt has an unresolved correctness finding.\n\n## Non-blocking\n\n- Formatting note.\n".into(),
    ];
    plan.agents.push(verifier);
    plan.tasks[2].agent = "reporter".into();
    plan.tasks[2].paths = vec!["verification.md".into()];
    plan.tasks[2].prompt = "verification.md".into();
    for task in &mut plan.tasks {
        task.test_command = vec!["git".into(), "diff".into(), "--check".into()];
    }
    let report = workflow::run(plan, &project, &run, 5).await.unwrap();
    assert_eq!(report.state, "failed");
    assert!(
        report
            .error
            .as_deref()
            .unwrap_or_else(|| panic!(
                "failed without a run error; tasks: {}",
                serde_json::to_string(&report.tasks).unwrap()
            ))
            .contains("blocking issue for one.txt"),
        "{:?}",
        report.error
    );
    assert_eq!(report.tests.len(), 4);
    let finding = &report.tests[3];
    assert_eq!(finding.task, "one.txt");
    assert_eq!(finding.exit_code, Some(1));
    let evidence = fs::read_to_string(&finding.stderr).unwrap();
    assert!(evidence.contains("one.txt has an unresolved correctness finding"));
    assert!(!evidence.contains("Formatting note"));
    assert!(workflow::approve(&run, &report.candidate.unwrap().commit).is_err());
    assert!(!project.join("one.txt").exists());
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn a_successful_test_that_mutates_a_candidate_cannot_approve_that_candidate() {
    use agentconductor::workflow;
    use std::fs;

    let (root, mut plan) = support::setup("worktree");
    let project = root.join("repo");
    let run = root.join("run");
    plan.tasks[0].test_command = vec![
        writer(&root),
        "one.txt".into(),
        "test changed working files".into(),
    ];
    let report = workflow::run(plan, &project, &run, 5).await.unwrap();
    assert_eq!(report.state, "failed");
    assert!(
        report
            .error
            .as_deref()
            .unwrap_or_else(|| panic!(
                "failed without a run error; tasks: {}",
                serde_json::to_string(&report.tasks).unwrap()
            ))
            .contains("test commands modified candidate files")
    );
    assert!(report.tests.iter().all(|test| test.exit_code == Some(0)));
    assert_eq!(report.tests.len(), 3);
    assert!(workflow::approve(&run, &report.candidate.unwrap().commit).is_err());
    assert!(!project.join("one.txt").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn long_multibyte_blocking_findings_remain_valid_and_are_bounded() {
    let finding = "가".repeat(1_000);
    let report = format!("## Blocking issues\n\n- {finding}\n");
    let result = blocking_findings(&report).expect("long finding must block approval");
    assert!(result.ends_with('…'));
    assert!(result.len() <= 2_048 + '…'.len_utf8());
    assert!(result.trim_end_matches('…').chars().all(|ch| ch == '가'));
    assert!(result.chars().count() < finding.chars().count());
}
