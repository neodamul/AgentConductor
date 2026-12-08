#![cfg(unix)]
use agentconductor::{plan::AgentProfile, quota};
use serde_json::{Value, json};
use std::{fs, os::unix::fs::PermissionsExt};

#[tokio::test]
async fn quota_metadata_only_calls_are_bounded_and_never_inherit_api_keys() {
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    let executable = root.join("codex");
    fs::write(
        &executable,
        r#"#!/bin/sh
set -eu
[ "$1" = "app-server" ]
[ -z "${OPENAI_API_KEY:-}" ] && [ -z "${CODEX_API_KEY:-}" ]
read -r init
case "$init" in *'"method":"initialize"'*) ;; *) exit 71;; esac
case "$AC_SCENARIO" in
  failed-init) echo '{"id":1,"error":{"message":"not available"}}'; exit;;
  oversized) awk 'BEGIN {for (i=0; i<1048577; i++) printf "x"; print ""}'; exit;;
  flood) awk 'BEGIN {for (i=0; i<128; i++) print "{}"}'; exit;;
  eof) exit;;
esac
echo '{"id":2,"result":{"rateLimits":{"primary":{"usedPercent":100}}}}'
echo '{"id":1,"result":{}}'
read -r ready
case "$ready" in *'"method":"initialized"'*) ;; *) exit 72;; esac
read -r quota
case "$quota" in *'"method":"account/rateLimits/read"'*) ;; *) exit 73;; esac
echo '{"id":2,"result":{"rateLimits":{"primary":{"usedPercent":27,"windowDurationMins":300}}}}'
"#,
    )
    .unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let mut profile: AgentProfile = serde_json::from_value(json!({
        "id":"codex","parser":"codex","executable":executable,"args":[],
        "environment":{"OPENAI_API_KEY":"fixture","CODEX_API_KEY":"fixture"},
    }))
    .unwrap();
    for (scenario, error) in [
        ("valid", None),
        ("failed-init", Some("metadata initialization failed")),
        ("oversized", Some("exceeds 1 MiB")),
        ("flood", Some("too many quota metadata events")),
        ("eof", Some("closed before quota metadata")),
    ] {
        profile
            .environment
            .insert("AC_SCENARIO".into(), scenario.into());
        let log = root.join(scenario);
        let result = quota::query(&profile, &log).await;
        if let Some(error) = error {
            assert!(result.unwrap_err().contains(error), "{scenario}");
        } else {
            let quota = result.unwrap();
            assert_eq!(quota.windows[0].remaining_percent, Some(73.0));
            assert_eq!(
                fs::read_to_string(log.join("stdout.jsonl"))
                    .unwrap()
                    .lines()
                    .count(),
                3
            );
        }
        let owner: Value =
            serde_json::from_slice(&fs::read(log.join("owner.json")).unwrap()).unwrap();
        assert_eq!(owner["phase"], "terminal");
        assert_eq!(owner["timed_out"], false);
    }
    fs::remove_dir_all(root).unwrap();
}
