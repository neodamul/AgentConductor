use agentconductor::{
    knowledge::{Lesson, Source},
    workflow,
};
use std::fs;
#[path = "support/workflow.rs"]
mod support;

fn draft() -> Lesson {
    Lesson {
        task: "one.txt".into(),
        context: "Authentication edge case".into(),
        failure: "Previous test omitted replay".into(),
        cause: "Only happy path verified".into(),
        response: "Add token replay assertions".into(),
        evidence: "Independent integration tests".into(),
        confidence: 0.8,
        revalidate: "Authentication changes".into(),
        sources: vec![Source {
            path: "base.txt".into(),
            sha256: workflow::digest(b"base\n"),
        }],
    }
}

#[tokio::test]
async fn exact_reviewed_lesson_is_assetized_and_changed_sources_are_excluded_from_handoff() {
    let (root, plan) = support::setup("shared");
    let dir = root.join("run");
    workflow::run(plan.clone(), &root.join("repo"), &dir, 5)
        .await
        .unwrap();
    let lesson = draft();
    let hash = workflow::digest(&serde_json::to_vec(&lesson).unwrap());
    assert!(workflow::knowledge_accept(&dir, &lesson, "wrong").is_err());
    let draft_file = root.join("lesson.json");
    fs::write(&draft_file, serde_json::to_vec_pretty(&lesson).unwrap()).unwrap();
    let digest = std::process::Command::new(env!("CARGO_BIN_EXE_agentconductor"))
        .arg("knowledge-digest")
        .arg(&draft_file)
        .output()
        .unwrap();
    assert!(digest.status.success());
    assert_eq!(String::from_utf8(digest.stdout).unwrap().trim(), hash);
    let accepted = std::process::Command::new(env!("CARGO_BIN_EXE_agentconductor"))
        .arg("knowledge-accept")
        .arg(&dir)
        .arg(&draft_file)
        .arg(&hash)
        .output()
        .unwrap();
    assert!(
        accepted.status.success(),
        "{}",
        String::from_utf8_lossy(&accepted.stderr)
    );
    let text = agentconductor::knowledge::context(&dir, &root.join("repo"), "one.txt").unwrap();
    assert!(text.contains("Add token replay assertions"));
    assert!(
        agentconductor::knowledge::context(&dir, &root.join("repo"), "two.txt")
            .unwrap()
            .is_empty()
    );
    assert!(dir.join("knowledge/wiki/index.md").exists());
    assert!(dir.join(format!("knowledge/wiki/{hash}.md")).exists());
    let log = fs::read_to_string(dir.join("knowledge/wiki/log.md")).unwrap();
    workflow::knowledge_accept(&dir, &lesson, &hash).unwrap();
    assert_eq!(
        fs::read_to_string(dir.join("knowledge/wiki/log.md")).unwrap(),
        log
    );
    workflow::revise(&dir, "one.txt", "Apply the reviewed lesson").unwrap();
    let rerun = workflow::resume_due(&dir, i64::MAX, 5).await.unwrap();
    let prompt = fs::read_to_string(rerun.tasks[0].artifacts.join("prompt.txt")).unwrap();
    assert!(prompt.contains("Add token replay assertions"));
    let other = fs::read_to_string(rerun.tasks[1].artifacts.join("prompt.txt")).unwrap();
    assert!(!other.contains("Add token replay assertions"));
    fs::write(root.join("repo/base.txt"), "changed\n").unwrap();
    assert!(
        agentconductor::knowledge::context(&dir, &root.join("repo"), "one.txt")
            .unwrap()
            .is_empty()
    );
    let status = agentconductor::knowledge::status(&dir, &root.join("repo")).unwrap();
    assert_eq!(status[0]["status"], "stale");
    fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn wiki_alias_failure_preserves_authoritative_review_and_never_writes_through_aliases() {
    let (root, plan) = support::setup("shared");
    let dir = root.join("run");
    workflow::run(plan, &root.join("repo"), &dir, 5)
        .await
        .unwrap();
    fs::create_dir(root.join("outside")).unwrap();
    std::os::unix::fs::symlink(root.join("outside"), dir.join("knowledge/wiki")).unwrap();
    let lesson = draft();
    let hash = workflow::digest(&serde_json::to_vec(&lesson).unwrap());
    let error = workflow::knowledge_accept(&dir, &lesson, &hash).unwrap_err();
    assert!(error.contains("saved in SQLite"));
    assert!(fs::read_dir(root.join("outside")).unwrap().next().is_none());
    assert_eq!(
        agentconductor::knowledge::status(&dir, &root.join("repo")).unwrap()[0]["status"],
        "fresh"
    );
    fs::remove_file(dir.join("knowledge/wiki")).unwrap();
    workflow::knowledge_accept(&dir, &lesson, &hash).unwrap();
    assert!(dir.join(format!("knowledge/wiki/{hash}.md")).exists());
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn unsupported_sources_cannot_be_promoted_as_canonical_knowledge() {
    let (root, plan) = support::setup("shared");
    let dir = root.join("run");
    workflow::run(plan.clone(), &root.join("repo"), &dir, 5)
        .await
        .unwrap();
    fs::write(root.join("repo/.env"), "synthetic secret").unwrap();
    for source in ["../outside.txt", ".env", ".git/config"] {
        let mut lesson = draft();
        lesson.sources[0].path = source.into();
        let hash = workflow::digest(&serde_json::to_vec(&lesson).unwrap());
        assert!(workflow::knowledge_accept(&dir, &lesson, &hash).is_err());
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join("repo/base.txt"), root.join("repo/alias.txt"))
            .unwrap();
        let mut lesson = draft();
        lesson.sources[0].path = "alias.txt".into();
        let hash = workflow::digest(&serde_json::to_vec(&lesson).unwrap());
        assert!(workflow::knowledge_accept(&dir, &lesson, &hash).is_err());
    }
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn invalid_lesson_metadata_and_untrusted_sources_are_never_persisted() {
    let (root, plan) = support::setup("shared");
    let run = root.join("run");
    let repo = root.join("repo");
    workflow::run(plan, &repo, &run, 5).await.unwrap();
    let mut lessons = Vec::new();
    let mut lesson = draft();
    lesson.confidence = 1.1;
    lessons.push(lesson);
    let mut lesson = draft();
    lesson.confidence = -0.1;
    lessons.push(lesson);
    let mut lesson = draft();
    lesson.task = "  ".into();
    lessons.push(lesson);
    let mut lesson = draft();
    lesson.response = "x".repeat(4097);
    lessons.push(lesson);
    let mut lesson = draft();
    lesson.sources.clear();
    lessons.push(lesson);
    let mut lesson = draft();
    lesson.sources = vec![lesson.sources[0].clone(); 9];
    lessons.push(lesson);
    fs::write(repo.join("large.txt"), vec![b"x"[0]; 1024 * 1024 + 1]).unwrap();
    let mut lesson = draft();
    lesson.sources[0].path = "large.txt".into();
    lessons.push(lesson);
    #[cfg(unix)]
    {
        fs::hard_link(repo.join("base.txt"), repo.join("hard-link.txt")).unwrap();
        let mut lesson = draft();
        lesson.sources[0].path = "hard-link.txt".into();
        lessons.push(lesson);
    }
    for lesson in lessons {
        let hash = workflow::digest(&serde_json::to_vec(&lesson).unwrap());
        assert!(workflow::knowledge_accept(&run, &lesson, &hash).is_err());
    }
    assert!(
        agentconductor::knowledge::status(&run, &repo)
            .unwrap()
            .is_empty()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn lesson_cli_rejects_large_or_malformed_documents_before_creating_state() {
    let root = std::env::temp_dir().join(format!(
        "ac-knowledge-input-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let lesson = root.join("lesson.json");
    let absent_run = root.join("absent-run");
    for body in [b"{malformed".to_vec(), vec![b"x"[0]; 16 * 1024 + 1]] {
        fs::write(&lesson, body).unwrap();
        for arguments in [
            vec!["knowledge-digest", lesson.to_str().unwrap()],
            vec![
                "knowledge-accept",
                absent_run.to_str().unwrap(),
                lesson.to_str().unwrap(),
                "digest",
            ],
        ] {
            let output = std::process::Command::new(env!("CARGO_BIN_EXE_agentconductor"))
                .args(arguments)
                .output()
                .unwrap();
            assert!(!output.status.success());
            assert!(!absent_run.exists());
        }
    }
    fs::remove_dir_all(root).unwrap();
}
