use super::*;

#[tokio::test]
async fn registration_rejects_missing_failed_oversized_and_malformed_cli_output() {
    let dir = root("describe-invalid");
    let missing = acio::describe(&dir.join("missing"), Duration::from_secs(2))
        .await
        .unwrap_err();
    assert!(missing.contains("spawn"));

    for (body, expected) in [
        ("exit 7\n", "exited"),
        ("printf not-json\n", "not JSON"),
        ("yes x | head -c 262145\n", "exceeds 256 KiB"),
    ] {
        let executable = script(&dir, body);
        let error = acio::describe(&executable, Duration::from_secs(5))
            .await
            .unwrap_err();
        assert!(error.contains(expected), "expected {expected}: {error}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn invalid_acio_input_is_rejected_before_a_subprocess_starts() {
    let dir = root("invalid-input");
    let executable = script(&dir, "touch should-not-exist\n");
    for input in [b"not-json".to_vec(), b"{}".to_vec()] {
        let mut process = spec(&dir, executable.clone());
        process.input = input;
        let error = acio::run(
            process,
            |_| async { Decision::Deny },
            acio::Options::default(),
        )
        .await
        .err()
        .unwrap();
        assert!(error.contains("invalid acio input"));
        assert!(!dir.join("should-not-exist").exists());
        assert!(!dir.join("attempt").exists());
    }
    std::fs::remove_dir_all(dir).unwrap();
}
