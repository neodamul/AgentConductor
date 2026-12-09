use super::*;

#[test]
fn final_reports_keep_only_the_latest_bounded_result_and_message() {
    let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "ac-phase-events-{}",
        crate::native_guard::session_id().unwrap()
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("events.jsonl");
    let lines = [
        json!({"kind":"result","payload":{"summary":"old"}}),
        json!({"kind":"progress","payload":{"item":{"type":"agent_message","text":"first"}}}),
        json!({"kind":"result","payload":{"summary":"new","detail":"한".repeat(3000)}}),
        json!({"kind":"progress","payload":{"item":{"type":"agent_message","text":"latest"}}}),
    ];
    fs::write(
        &file,
        lines
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    )
    .unwrap();
    let reports = final_reports(&file).unwrap();
    assert_eq!(reports.len(), 2);
    let result = reports
        .iter()
        .find(|item| item["kind"] == "result")
        .unwrap();
    assert!(result["text"].as_str().unwrap().contains("한"));
    assert!(!result["text"].as_str().unwrap().contains("old"));
    assert_eq!(result["truncated"], true);
    assert!(result["text"].as_str().unwrap().chars().count() <= 2048);
    let message = reports
        .iter()
        .find(|item| item["kind"] == "agent_message")
        .unwrap();
    assert!(message["text"].as_str().unwrap().contains("latest"));
    assert_eq!(message["truncated"], false);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn malformed_or_excessive_phase_evidence_is_rejected() {
    let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "ac-phase-invalid-{}",
        crate::native_guard::session_id().unwrap()
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("events.jsonl");
    fs::write(&file, "{not json}\n").unwrap();
    assert!(final_reports(&file).is_err());
    fs::write(&file, vec![b"x"[0]; 1024 * 1024 + 1]).unwrap();
    assert!(final_reports(&file).unwrap_err().contains("1 MiB"));
    assert!(text(&file, 256).unwrap_err().contains("exceeds"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replan_evidence_checks_the_whole_file_even_when_the_preview_is_truncated() {
    let dir = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "ac-phase-hash-{}",
        crate::native_guard::session_id().unwrap()
    ));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("test.log");
    fs::write(&file, b"prefix and additional evidence").unwrap();
    let digest = crate::workflow::digest(b"prefix and additional evidence");
    let result = log_evidence(&file, &digest, 6).unwrap();
    assert_eq!(result["text"], "prefix");
    assert_eq!(result["truncated"], true);
    assert_eq!(result["bytes"], 30);
    fs::write(&file, b"prefix and altered evidence").unwrap();
    assert!(
        log_evidence(&file, &digest, 6)
            .unwrap_err()
            .contains("changed")
    );
    assert!(log_evidence(&dir.join("missing"), &digest, 6).is_err());
    fs::remove_dir_all(dir).unwrap();
}
