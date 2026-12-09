use agentconductor::mcp::{Settings, references};
use serde_json::json;
#[test]
fn opencode_jsonc_and_explicit_references() {
    let settings = Settings::parse(r#"{// comment
      "mcp":{"company":{"type":"local","command":["company-mcp"],"environment":{"TOKEN":"{env:COMPANY_TOKEN}"},"enabled":true,}},
      "goal_sources":{"jira":{"server":"company","tool":"get_issue","arguments":{"issue_key":"{id}"},"read_only":true}}
    }"#).unwrap();
    assert_eq!(settings.mcp.len(), 1);
    assert_eq!(
        references("Implement jira:EMM-52599. Ref confluence:53553565, confluence:53553565")
            .unwrap()
            .len(),
        2
    );
    assert!(references("EMM-52599 and 53553565").unwrap().is_empty());
    assert!(
        Settings::parse(&json!({"mcp":{"x":{"type":"local","command":[]}}}).to_string()).is_err()
    );
}
#[test]
fn credentials_must_be_references_and_tools_explicitly_read_only() {
    for value in [
        json!({"mcp":{"x":{"type":"remote","url":"https://example.org/mcp","headers":{"Authorization":"Bearer secret"}}}}),
        json!({"mcp":{"x":{"type":"local","command":["mcp"]}},"goal_sources":{"jira":{"server":"x","tool":"write_issue","arguments":{"id":"{id}"},"read_only":false}}}),
    ] {
        assert!(Settings::parse(&value.to_string()).is_err());
    }
}

#[test]
fn server_configuration_rejects_unsafe_urls_commands_and_excessive_limits() {
    for server in [
        json!({"type":"remote","url":"http://example.com/mcp"}),
        json!({"type":"remote","url":"https://user@example.com/mcp"}),
        json!({"type":"remote","url":"https://example.com/mcp?token=secret"}),
        json!({"type":"remote","url":"https://example.com/#fragment"}),
        json!({"type":"remote","url":"https://example.com/","oauth":"secret"}),
        json!({"type":"remote","url":"https://example.com/","oauth":{"clientSecret":"literal"}}),
        json!({"type":"local","command":[""]}),
        json!({"type":"local","command":["mcp\nother"]}),
        json!({"type":"local","command":["mcp"],"timeout":99}),
        json!({"type":"local","command":["mcp"],"timeout":60001}),
        json!({"type":"local","command":["mcp"],"environment":{"TOKEN":"literal"}}),
    ] {
        assert!(
            Settings::parse(&json!({"mcp":{"server":server}}).to_string()).is_err(),
            "{server}"
        );
    }
    for url in [
        "https://example.org/mcp",
        "http://127.0.0.1:7000/mcp",
        "http://localhost:7000/mcp",
    ] {
        let settings = json!({"mcp":{"server":{"type":"remote","url":url,"headers":{"Authorization":"Basic {env:AC_MCP_FIXTURE}"}}}});
        assert!(Settings::parse(&settings.to_string()).is_ok(), "{url}");
    }
    let servers = (0..9)
        .map(|i| (format!("s{i}"), json!({"type":"local","command":["mcp"]})))
        .collect::<serde_json::Map<String, serde_json::Value>>();
    assert!(Settings::parse(&json!({"mcp":servers}).to_string()).is_err());
}

#[test]
fn source_bindings_require_registered_read_only_servers_and_an_id_placeholder() {
    let base = json!({"mcp":{"server":{"type":"local","command":["mcp"]}}});
    for binding in [
        json!({"server":"missing","tool":"get","arguments":{"key":"{id}"},"read_only":true}),
        json!({"server":"server","tool":"get","arguments":{"key":"literal"},"read_only":true}),
        json!({"server":"server","tool":"get","arguments":{"key":"{id}"},"read_only":false}),
        json!({"server":"server","tool":"","arguments":{"key":"{id}"},"read_only":true}),
        json!({"server":"server","tool":"get","arguments":"{id}","read_only":true}),
    ] {
        let mut settings = base.clone();
        settings["goal_sources"]["jira"] = binding.clone();
        assert!(Settings::parse(&settings.to_string()).is_err(), "{binding}");
    }
}

#[test]
fn jsonc_comments_and_trailing_commas_preserve_strings_and_reject_incomplete_input() {
    let raw = r#"{
        /* a comment, } */
        "mcp": {
            "company": {
                "type": "remote",
                "url": "https://example.org/path//nested",
                "headers": {"Authorization": "Bearer {env:COMPANY_TOKEN}",},
            },
        }, // end
    }"#;
    let settings = Settings::parse(raw).unwrap();
    let saved = serde_json::to_value(settings).unwrap();
    assert_eq!(
        saved["mcp"]["company"]["url"],
        "https://example.org/path//nested"
    );
    assert_eq!(
        saved["mcp"]["company"]["headers"]["Authorization"],
        "Bearer {env:COMPANY_TOKEN}"
    );
    for value in ["/* unfinished", "{\"mcp\":", "[]", &" ".repeat(49153)] {
        assert!(Settings::parse(value).is_err());
    }
}
