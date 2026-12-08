#![cfg(unix)]
#[path = "support/workflow.rs"]
mod support;
use agentconductor::{models, protocol::Provider};

#[tokio::test]
async fn native_catalogs_are_queried_without_prompting_a_model_or_api_key() {
    for provider in [Provider::Claude, Provider::Codex, Provider::OpenCode] {
        let (root, plan) = support::setup("shared");
        let mut profile = plan.agents[0].clone();
        profile.parser = provider;
        let catalog = models::discover(&profile, &root.join("catalog"))
            .await
            .unwrap();
        assert_eq!(catalog.models, ["local/one", "local/two"]);
        assert_eq!(catalog.cli_version, "mock 0.1");
        assert!(catalog.queried_at > 0);
        assert!(!catalog.source.contains("api_key"));
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn malformed_or_empty_catalog_is_rejected_and_model_names_are_not_invented() {
    assert!(models::parse_catalog(Provider::Claude, &serde_json::json!({"response":{}})).is_err());
    assert!(
        models::parse_catalog(
            Provider::Codex,
            &serde_json::json!({"result":{"data":[{"model":"--unsafe"}]}})
        )
        .is_err()
    );
}

#[tokio::test]
async fn codex_follows_model_cursors_and_refuses_incomplete_responses() {
    use std::{fs, os::unix::fs::PermissionsExt};

    let (root, plan) = support::setup("shared");
    let executable = root.join("codex");
    fs::write(
        &executable,
        r#"#!/bin/sh
set -eu
if [ "$1" = "--version" ]; then
  echo 'codex 0.1'
  exit
fi
[ "$1" = 'app-server' ]
read -r initialize
case "$initialize" in *'"method":"initialize"'*) ;; *) exit 11;; esac
case "${AC_MODEL_SCENARIO:-}" in
  failed-init) echo '{"id":1,"error":{"message":"unavailable"}}'; exit;;
  oversized) awk 'BEGIN {for (i=0; i<1048577; i++) printf "x"; print ""}'; exit;;
esac
echo '{"id":1,"result":{}}'
read -r initialized
case "$initialized" in *'"method":"initialized"'*) ;; *) exit 12;; esac
read -r first
case "$first" in *'"id":2'*'"method":"model/list"'*) ;; *) exit 13;; esac
echo '{"id":2,"result":{"data":[{"model":"beta"},{"model":"zeta"}],"nextCursor":"next-page"}}'
read -r second
case "$second" in *'"id":3'*'"cursor":"next-page"'*) ;; *) exit 14;; esac
[ "$AC_MODEL_SCENARIO" != 'closed' ] || exit
echo '{"id":3,"result":{"data":[{"model":"alpha"},{"model":"beta"}],"nextCursor":null}}'
"#,
    )
    .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let mut profile = plan.agents[0].clone();
    profile.parser = Provider::Codex;
    profile.executable = executable.to_string_lossy().into();
    for (scenario, error) in [
        ("valid", None),
        ("failed-init", Some("Codex initialize failed")),
        (
            "closed",
            Some("CLI closed before returning a model catalog"),
        ),
        ("oversized", Some("discovery event exceeded limit")),
    ] {
        profile
            .environment
            .insert("AC_MODEL_SCENARIO".into(), scenario.into());
        let output = root.join(scenario);
        let result = models::discover(&profile, &output).await;
        if let Some(error) = error {
            assert!(result.unwrap_err().contains(error), "{scenario}");
        } else {
            assert_eq!(result.unwrap().models, ["alpha", "beta", "zeta"]);
            let events = fs::read_to_string(output.join("query-stdout.jsonl")).unwrap();
            assert_eq!(events.lines().count(), 3);
            assert!(events.contains("next-page"));
        }
    }
    fs::remove_dir_all(root).unwrap();
}
