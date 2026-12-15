use super::clip_fields;

/// GitHub #1310: a long command is shortened inside the JSON, so the recorded input still parses.
#[test]
fn a_long_tool_input_stays_parseable() {
    let command = format!("cat > docs/a.md <<'EOF'\n{}\nEOF", "x".repeat(10_000));
    let input = serde_json::json!({"command": command, "description": "Write docs"});
    let text = clip_fields(&input, 4096).to_string();
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    let kept = parsed["command"].as_str().unwrap();
    assert!(kept.starts_with("cat > docs/a.md <<'EOF'") && kept.ends_with('…'));
    assert!(kept.len() <= 4096 + '…'.len_utf8());
    assert_eq!(parsed["description"], "Write docs");
}
