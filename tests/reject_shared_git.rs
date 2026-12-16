//! GitHub #1326: rejecting a shared-mode run in a Git workspace restores the files its tasks wrote,
//! so the next plan does not ask to commit the rejected work.
#![cfg(unix)]
#[path = "support/workflow.rs"]
mod support;
use agentconductor::{git::Repository, workflow};

#[tokio::test]
async fn rejecting_a_shared_git_run_removes_the_candidate_files() {
    let (root, plan) = support::setup("shared");
    let (repo, run) = (root.join("repo"), root.join("run"));
    let report = workflow::run(plan, &repo, &run, 10).await.unwrap();
    assert_eq!(report.state, "waiting_approval", "{:?}", report.error);
    let git = Repository::open(&repo).unwrap();
    let status = || {
        git.text(&["status", "--porcelain", "--untracked-files=all"])
            .unwrap()
    };
    assert!(!status().is_empty(), "tasks wrote into the working tree");

    workflow::reject(&run, "not wanted").unwrap();
    assert_eq!(status(), "", "rejected files are gone");
    assert_eq!(
        std::fs::read_to_string(repo.join("base.txt")).unwrap(),
        "base\n"
    );
    assert_eq!(workflow::load(&run).unwrap().state, "rejected");
    std::fs::remove_dir_all(root).unwrap();
}
