use agentconductor::failure_policy::{Action, Decision, Kind, Observation, Stage, policy_for};
use agentconductor::plan::AgentProfile;
use agentconductor::quota;

fn claude_profile() -> AgentProfile {
    serde_json::from_str(r#"{"id":"claude","parser":"claude","executable":"claude","args":[]}"#)
        .unwrap()
}

fn screen(text: &str) -> Decision {
    policy_for(&claude_profile()).decide(&Observation::text(Stage::Terminal, text, 0))
}

fn signed_out(input: &[u8]) -> bool {
    serde_json::from_slice(input).is_ok_and(|payload| {
        let mut obs = Observation::text(Stage::AuthProbe, "", 0);
        obs.payload = &payload;
        policy_for(&claude_profile()).decide(&obs).kind == Kind::SignedOut
    })
}
use agentconductor::ui::messages::text;
#[test]
fn screen_reader_usage_reports_windows_without_confusing_stats_or_costs() {
    let text = "\x1b[2KSettings  Status Config Usage Stats\r\nTotal cost: $0.0000\nCurrent session\n100% 100% used\nResets 2:09pm (Asia/Seoul)\nCurrent week (all models)\n43% 43% used\nResets Oct 12 at 2:59am (Asia/Seoul)\nWhat's contributing to your limits usage?\n99% of your usage came from sessions active for 8+ hours\n";
    let value = quota::parse_claude_usage(text, 1000).unwrap();
    assert_eq!(value.windows.len(), 2);
    assert_eq!(value.windows[0].remaining_percent, Some(0.0));
    assert_eq!(value.windows[1].remaining_percent, Some(57.0));
    assert!(quota::parse_claude_usage("Permission Required: Accessing workspace", 1000).is_err());
    assert!(quota::parse_claude_usage("Current session\n143% used", 1000).is_err());
    assert!(quota::parse_claude_usage("Total cost: $1.00\nUsage: 100 input", 1000).is_err());
}

#[test]
fn per_model_week_never_overwrites_the_all_models_week() {
    // Screen captured from Claude Code 2.1.296 on Windows (Team plan).
    let text = "Current session\n1% 1% used\nResets 7:20pm (Asia/Seoul)\nCurrent week (all models)\n1% 1% used\nResets Oct 15, 12am (Asia/Seoul)\nCurrent week (Fable)\n0% 0% used\nCurrent week (Opus)\n5% 5% used\nWhat's contributing to your limits usage?\n";
    let value = quota::parse_claude_usage(text, 1000).unwrap();
    let used = |label: &str| {
        value
            .windows
            .iter()
            .find(|w| w.label == label)
            .and_then(|w| w.used_percent)
    };
    assert_eq!(value.windows.len(), 4);
    assert_eq!(used("five_hour"), Some(1.0));
    assert_eq!(used("seven_day"), Some(1.0));
    assert_eq!(used("seven_day_fable"), Some(0.0));
    assert_eq!(used("seven_day_opus"), Some(5.0));
}

#[cfg(any(target_os = "macos", windows))]
#[tokio::test]
async fn empty_project_folder_is_reported_before_any_process_starts() {
    use std::{fs, path::Path, process::Command};
    let root = std::env::temp_dir().join(format!(
        "ac-quota-preflight-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    fs::create_dir(&root).unwrap();
    let executable = root
        .join("claude-fixture")
        .with_extension(std::env::consts::EXE_EXTENSION);
    assert!(
        Command::new("rustc")
            .args(["tests/support/claude_quota_preflight.rs", "-o"])
            .arg(&executable)
            .status()
            .unwrap()
            .success()
    );
    let marker = root.join("launch");
    let logs = root.join("logs");
    let non_dir = root.join("file");
    fs::write(&non_dir, "").unwrap();
    let profile = serde_json::from_value(serde_json::json!({
        "id":"claude","parser":"claude","executable":executable,"args":[],
        "environment":{"AC_QUOTA_LAUNCH_MARKER":marker}
    }))
    .unwrap();
    for project in [Path::new(""), &root.join("missing"), &non_dir] {
        let error = quota::query_claude(&profile, &logs, project)
            .await
            .unwrap_err();
        assert!(!marker.exists(), "auth started for {project:?}: {error}");
        assert_eq!(error, text("failure.claude.no_project_folder"));
    }
    let error = quota::query_claude(&profile, &logs, &root)
        .await
        .unwrap_err();
    assert_eq!(error, text("failure.claude.signed_out"));
    assert_eq!(fs::read_to_string(marker).unwrap(), "auth status --json");
    assert!(!logs.exists());
    fs::remove_dir_all(root).unwrap();
}

#[cfg(target_os = "macos")]
#[tokio::test]
#[ignore = "requires an existing authenticated Claude subscription and trusted repository"]
async fn authenticated_claude_usage_has_zero_generation_and_reaps_owned_process() {
    let root = std::env::temp_dir().join(format!(
        "ac-live-usage-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    let profile = serde_json::from_value(
        serde_json::json!({"id":"claude","parser":"claude","executable":"claude","args":[]}),
    )
    .unwrap();
    let snapshot = quota::query_claude(
        &profile,
        &root,
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")),
    )
    .await
    .unwrap();
    assert!(!snapshot.windows.is_empty());
    let raw = std::fs::read_to_string(root.join("stdout.terminal")).unwrap();
    let compact = raw.split_whitespace().collect::<String>();
    assert!(compact.contains("Totalduration(API):0s"));
    assert!(compact.contains("Totalcost:$0.0000"));
    let owner: agentconductor::process::Ownership =
        serde_json::from_slice(&std::fs::read(root.join("owner.json")).unwrap()).unwrap();
    for _ in 0..50 {
        if owner.ensure_quiescent().is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    owner.ensure_quiescent().unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn explicit_enterprise_header_is_preserved_but_never_inferred_from_windows() {
    let text = "Claude Enterprise plan\nCurrent session\n27% used\nCurrent week\n64% used\n";
    let value = agentconductor::quota::parse_claude_usage(text, 1000).unwrap();
    assert_eq!(value.plan_type.as_deref(), Some("enterprise"));
    let plain = agentconductor::quota::parse_claude_usage(
        &text.replace("Claude Enterprise plan", "Claude Code"),
        1000,
    )
    .unwrap();
    assert!(plain.plan_type.is_none());
}

#[test]
fn first_run_stops_the_query_and_trust_is_recognised() {
    // DD-94: screen reported from a real Windows machine; first-run setup is not answered.
    let onboarding = "Welcome to Claude Code v2.1.218\nLet's get started.\nChoose the text style that looks best with your terminal\nEnter selection [1-7], or Escape to cancel:";
    assert_eq!(screen(onboarding).action, Action::Block);
    assert_eq!(screen(onboarding).message, "failure.claude.first_run_setup");
    // The folder-trust screen is answered by the collector, not reported as a blocker.
    assert_eq!(screen("Permission Required: trust").action, Action::Retry);
    assert_eq!(
        screen("Do you trust the files in this folder?").kind,
        Kind::TrustPrompt
    );
    assert_eq!(
        quota::claude_trust_answer("Do you trust the files in this folder?"),
        b"\r"
    );
    // Screen-reader mode: "Enter y/n:", repeated as "Please answer y or n." after Enter.
    for prompt in [
        "y. Yes, I trust this folder\nEnter y/n:",
        "Please answer y or n.",
    ] {
        assert_eq!(screen(prompt).kind, Kind::TrustPrompt);
        assert_eq!(quota::claude_trust_answer(prompt), b"y\r");
    }
    assert_eq!(
        screen("Claude Code v2\n$\nCurrent session\n27% used").kind,
        Kind::TaskFailure
    );
}

#[test]
fn signed_out_and_expired_screens_stop_the_query_with_one_message() {
    // GitHub #317: a never-signed-in CLI and an expired login are told the same way.
    for screen in [
        "Claude Code v2.1.296\nNot logged in · Please run /login\n$",
        "Welcome to Claude Code v2.1.296\nSelect login method:\n 1. Claude account with subscription",
        "Claude Code v2.1.296\n$ /usage\nOAuth token has expired. Please run /login",
    ] {
        let blocker = self::screen(screen);
        assert_eq!(blocker.message, "failure.claude.signed_out", "{screen}");
        assert!(text(blocker.message).contains("/login"));
        assert!(!quota::claude_usage_ready(screen), "{screen}");
    }
    assert_eq!(
        screen("Claude Code v2\n$\nCurrent session\n27% used").kind,
        Kind::TaskFailure
    );
}

#[test]
fn codex_signed_out_or_expired_errors_share_one_message_and_api_key_keeps_its_own() {
    let signed_out = [
        "codex account authentication required to read rate limits",
        "failed to fetch codex rate limits: 401 Unauthorized",
        "Your access token could not be refreshed because your refresh token has expired. Please log out and sign in again.",
    ];
    for detail in signed_out {
        let message = quota::codex_rate_limit_error(detail);
        assert_eq!(message, text("failure.codex.signed_out"), "{detail}");
        assert!(message.contains("codex login"));
    }
    let api_key =
        quota::codex_rate_limit_error("chatgpt authentication required to read rate limits");
    assert_eq!(api_key, text("failure.codex.account_mode"));
    assert_eq!(
        quota::codex_rate_limit_error("boom"),
        text("failure.codex.quota_query")
    );
}

#[test]
fn screen_reader_reset_time_retains_timezone_and_next_day() {
    use agentconductor::availability::parse_time;
    let observed = parse_time("2026-10-14T01:50:00+09:00").unwrap();
    let value=quota::parse_claude_usage("Current session\n100% used\nResets 2:50am (Asia/Seoul)\nCurrent week (all models)\n20% used\nResets Oct 15, 12am (Asia/Seoul)\n",observed).unwrap();
    assert_eq!(
        value
            .windows
            .iter()
            .find(|w| w.label == "five_hour")
            .unwrap()
            .resets_at,
        Some(parse_time("2026-10-14T02:50:00+09:00").unwrap())
    );
    let observed = parse_time("2026-12-31T23:50:00+09:00").unwrap();
    let value = quota::parse_claude_usage(
        "Current session\n100% used\nResets 2:50am (Asia/Seoul)\n",
        observed,
    )
    .unwrap();
    assert_eq!(
        value.windows[0].resets_at,
        Some(parse_time("2027-01-01T02:50:00+09:00").unwrap())
    );
}
#[test]
fn screen_reader_reset_does_not_guess_unknown_timezones() {
    let value = quota::parse_claude_usage(
        "Current session\n100% used\nResets 2:50am (Unknown/Zone)\n",
        1791910000,
    )
    .unwrap();
    assert_eq!(value.windows[0].resets_at, None);
}
#[test]
fn auth_status_names_only_an_explicit_signed_out_cli() {
    // GitHub #1079: `claude auth status --json` pre-flight; anything unclear falls back to the screen check.
    assert!(signed_out(
        br#"{"loggedIn":false,"authMethod":"none","loginExpiresAt":null}"#
    ));
    assert!(signed_out(b"  {\"loggedIn\":false}\r\n"));
    assert!(!signed_out(
        br#"{"loggedIn":true,"authMethod":"claude.ai"}"#
    ));
    assert!(!signed_out(b"{}"));
    assert!(!signed_out(b"error: unknown command 'auth'"));
    assert!(!signed_out(b""));
}
