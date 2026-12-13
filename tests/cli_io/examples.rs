use super::*;
#[cfg(unix)]
#[test]
fn the_minimal_cli_example_speaks_the_protocol() {
    let script = format!("{DIR}/examples/minimal-cli.sh");
    let run = |args: &[&str], stdin: &str| {
        use std::io::Write;
        let mut child = std::process::Command::new("sh")
            .arg(&script)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
    };
    let describe: serde_json::Value = serde_json::from_str(&run(&["--acio-describe"], "")).unwrap();
    assert_eq!(cli_io::validate("describe", &describe), Ok(()));
    let input = fs::read_to_string(format!("{DIR}/examples/valid/input-ask.json")).unwrap();
    assert_eq!(
        cli_io::validate_stream("events", &run(&[], &input), Rules::default()),
        Ok(())
    );
}

#[test]
fn the_io_command_prints_schemas_and_validates_files() {
    let exe = env!("CARGO_BIN_EXE_agentconductor");
    let out = std::process::Command::new(exe)
        .args(["io", "schema", "event"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        cli_io::schema("event").unwrap()
    );
    let ok = format!("{DIR}/examples/valid/events-chat.jsonl");
    let out = std::process::Command::new(exe)
        .args(["io", "validate", "events", &ok])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bad = format!("{DIR}/examples/invalid/event-seq-zero.jsonl");
    let out = std::process::Command::new(exe)
        .args(["io", "validate", "events", &bad])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("line 1"));
    let out = std::process::Command::new(exe)
        .args([
            "io",
            "validate",
            "agent",
            &format!("{DIR}/presets/codex.json"),
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
}

#[test]
fn the_pattern_subset_and_time_zones_behave() {
    let input = |language: &str| serde_json::json!({"schema":"acio.input/1","request_id":"r","mode":"ask","instruction":{"text":"q","language":language},"workspace":{"root":"/w","access":"read_only"}});
    for ok in ["ko", "en", "en-US"] {
        assert_eq!(cli_io::validate("input", &input(ok)), Ok(()), "{ok}");
    }
    for bad in ["korean", "KO", "en-us", "e", "en-US-x"] {
        assert!(cli_io::validate("input", &input(bad)).is_err(), "{bad}");
    }
    let session = |ts: &str| ev(1, ts, "session", serde_json::json!({"session_id":"s"}));
    let result = |ts: &str| {
        ev(
            2,
            ts,
            "result",
            serde_json::json!({"status":"success","summary":"ok"}),
        )
    };
    // 10:00 at +09:00 is 01:00Z; the next event one second later in UTC is in order, one second earlier is not.
    let ordered = stream(&[
        session("2026-10-28T10:00:00+09:00"),
        result("2026-10-28T01:00:01.500Z"),
    ]);
    assert_eq!(
        cli_io::validate_stream("events", &ordered, Rules::default()),
        Ok(())
    );
    let backwards = stream(&[
        session("2026-10-28T10:00:00+09:00"),
        result("2026-10-27T23:59:59Z"),
    ]);
    assert!(
        cli_io::validate_stream("events", &backwards, Rules::default())
            .unwrap_err()
            .contains("ts")
    );
    let leap_day = stream(&[
        session("2028-02-29T00:00:00Z"),
        result("2028-03-01T00:00:00Z"),
    ]);
    assert_eq!(
        cli_io::validate_stream("events", &leap_day, Rules::default()),
        Ok(())
    );
    let not_leap = stream(&[
        session("2027-02-29T00:00:00Z"),
        result("2027-03-01T00:00:00Z"),
    ]);
    assert!(cli_io::validate_stream("events", &not_leap, Rules::default()).is_err());
}
