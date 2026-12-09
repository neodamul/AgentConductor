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

#[tokio::test]
async fn custom_model_discovery_uses_the_configured_cli_output_shape() {
    use agentconductor::plan::AgentProfile;
    use serde_json::json;
    use std::fs;

    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    let mut profile: AgentProfile = serde_json::from_value(json!({
        "id":"local","parser":"custom","executable":"/bin/echo","args":[]
    }))
    .unwrap();
    assert!(
        models::discover(&profile, &root.join("unconfigured"))
            .await
            .unwrap_err()
            .contains("not configured")
    );
    profile.model_discovery = Some(
        serde_json::from_value(json!({
            "args":[r#"{"models":[{"id":"local/one"},{"id":"local/one"},{"id":"local/two"}]}"#],
            "models_pointer":"/models","model_pointer":"/id"
        }))
        .unwrap(),
    );
    let discovered = models::discover(&profile, &root.join("object-list"))
        .await
        .unwrap();
    assert_eq!(discovered.models, ["local/one", "local/two"]);
    assert_eq!(discovered.cli_version, "configured");
    assert!(root.join("object-list/query/stdout.jsonl").is_file());

    let config = profile.model_discovery.as_mut().unwrap();
    config.models_pointer = "".into();
    config.model_pointer = "".into();
    config.args = vec![r#"["ac/small","ac/big"]"#.into()];
    let discovered = models::discover(&profile, &root.join("string-list"))
        .await
        .unwrap();
    assert_eq!(discovered.models, ["ac/small", "ac/big"]);

    for (directory, executable, args, error) in [
        (
            "not-json",
            "/bin/echo",
            vec!["bad output"],
            "did not return one JSON document",
        ),
        (
            "missing-id",
            "/bin/echo",
            vec![r#"[{"id":"nested"}]"#],
            "did not select a string",
        ),
        ("empty", "/bin/echo", vec!["[]"], "empty model catalog"),
        (
            "bad-item",
            "/bin/echo",
            vec![r#"["--bad"]"#],
            "invalid catalog model ID",
        ),
        (
            "oversized",
            "/usr/bin/awk",
            vec!["BEGIN {for (i=0; i<1048577; i++) printf \"x\"}"],
            "exceeds 1 MiB",
        ),
        (
            "failed",
            "/usr/bin/false",
            vec![],
            "custom model query failed",
        ),
    ] {
        profile.executable = executable.into();
        profile.model_discovery.as_mut().unwrap().args =
            args.into_iter().map(str::to_owned).collect();
        let result = models::discover(&profile, &root.join(directory)).await;
        assert!(result.unwrap_err().contains(error), "{directory}");
    }
    profile.executable = "/bin/echo".into();
    let config = profile.model_discovery.as_mut().unwrap();
    config.models_pointer = "/models".into();
    config.args = vec!["{}".into()];
    assert!(
        models::discover(&profile, &root.join("missing-list"))
            .await
            .unwrap_err()
            .contains("did not select an array")
    );
    fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn opencode_discovery_rejects_failed_or_malformed_cli_results() {
    use std::{fs, os::unix::fs::PermissionsExt};

    let (root, plan) = support::setup("shared");
    let executable = root.join("opencode-errors");
    fs::write(
        &executable,
        r#"#!/bin/sh
if [ "$1" = "--version" ]; then
  [ "$AC_SCENARIO" != "version-error" ] || exit 1
  echo "opencode 1.0"
  exit
fi
[ "$1" = "models" ] || exit 2
case "$AC_SCENARIO" in
  query-error) exit 1;;
  empty) exit 0;;
  missing-provider) echo model;;
  whitespace) echo "provider/bad name";;
  unsafe) echo "-provider/model";;
  valid) printf "provider/one\nprovider/two\n";;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let mut profile = plan.agents[0].clone();
    profile.parser = Provider::OpenCode;
    profile.executable = executable.to_string_lossy().into();
    for (scenario, expected) in [
        ("version-error", Some("CLI version query failed")),
        ("query-error", Some("OpenCode model query failed")),
        ("empty", Some("invalid OpenCode model listing")),
        ("missing-provider", Some("invalid OpenCode model listing")),
        ("whitespace", Some("invalid OpenCode model listing")),
        ("unsafe", Some("invalid OpenCode model listing")),
        ("valid", None),
    ] {
        profile
            .environment
            .insert("AC_SCENARIO".into(), scenario.into());
        let result = models::discover(&profile, &root.join(scenario)).await;
        if let Some(expected) = expected {
            assert!(result.unwrap_err().contains(expected), "{scenario}");
        } else {
            assert_eq!(result.unwrap().models, ["provider/one", "provider/two"]);
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn model_catalogs_ignore_hidden_entries_and_reject_malformed_identifiers() {
    use serde_json::json;

    let claude = json!({"response":{"response":{"models":[
        {"value":"claude-public"}, {"value":"claude-public"},
        {"value":"claude-hidden","hidden":true}
    ]}}});
    assert_eq!(
        models::parse_catalog(Provider::Claude, &claude).unwrap(),
        ["claude-public"]
    );
    for bad in [json!({}), json!({"model":""}), json!({"model":"two words"})] {
        assert!(models::parse_catalog(Provider::Codex, &json!({"result":{"data":[bad]}})).is_err());
    }
    let hidden = json!({"result":{"data":[{"model":"secret","hidden":true}]}});
    assert!(models::parse_catalog(Provider::Codex, &hidden).is_err());
    assert!(models::parse_catalog(Provider::OpenCode, &json!({})).is_err());
}
