use agentconductor::{agent_settings, failure_policy::Kind, protocol::Provider};
use std::collections::BTreeSet;

#[test]
fn every_kind_and_preset_rule_has_a_documented_row() {
    // A Windows checkout may carry CRLF line endings.
    let doc = include_str!("../docs/agent-cli-errors.md").replace("\r\n", "\n");
    let source = include_str!("../src/failure_policy/mod.rs").replace("\r\n", "\n");
    let kinds = source
        .split_once("pub enum Kind {\n")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    let schema: serde_json::Value =
        serde_json::from_str(agentconductor::cli_io::schema("agent").unwrap()).unwrap();
    let schema_names = schema["properties"]["x-failures"]["items"]["properties"]["kind"]["enum"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect::<BTreeSet<_>>();
    let source_names = kinds
        .lines()
        .map(|line| {
            line.trim().trim_end_matches(',').chars().enumerate().fold(
                String::new(),
                |mut out, (i, c)| {
                    if c.is_ascii_uppercase() && i > 0 {
                        out.push('_');
                    }
                    out.push(c.to_ascii_lowercase());
                    out
                },
            )
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(
        source_names
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        schema_names
    );
    for k in &source_names {
        let _: Kind = serde_json::from_value(serde_json::json!(k)).unwrap();
        assert!(
            doc.lines()
                .any(|line| line.starts_with(&format!("| `{k}` |"))),
            "{k}"
        );
    }
    for (name, provider) in [
        ("Claude Code", Provider::Claude),
        ("Codex", Provider::Codex),
        ("OpenCode", Provider::OpenCode),
    ] {
        let preset = agent_settings::preset(provider).unwrap();
        for rule in &preset.failures {
            let k = serde_json::to_value(rule.kind).unwrap();
            assert!(
                doc.lines().any(
                    |line| line.starts_with(&format!("| {name} | `{}` |", k.as_str().unwrap()))
                )
            );
        }
    }
    let en: serde_json::Value =
        serde_json::from_str(include_str!("../src/ui/messages/en.json")).unwrap();
    for span in doc.split('`').filter(|span| span.starts_with("failure.")) {
        assert!(en[span].is_string(), "{span}");
    }
    let ko: serde_json::Value =
        serde_json::from_str(include_str!("../src/ui/messages/ko.json")).unwrap();
    for (id, translated) in en
        .as_object()
        .unwrap()
        .iter()
        .filter(|(k, _)| k.starts_with("failure."))
    {
        assert!(ko[id].is_string(), "{id}");
        assert_ne!(*translated, ko[id], "{id}");
    }
}
