//! GitHub #1312 (plan 4.1): every request kind the backend accepts from the UI is listed in
//! `tests/e2e/coverage.json`, either with the walkthrough step that sends it or with an exemption.
use std::collections::BTreeSet;
use std::fs;

const ENUMS: [&str; 5] = [
    "src/ui.rs",
    "src/bug_report.rs",
    "src/ui/dispatch/navigation.rs",
    "src/ui/setup/request.rs",
    "src/ui/controller/action.rs",
];

fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// Variant names of each `#[serde(tag = "kind", rename_all = "snake_case")]` enum.
fn enum_kinds(source: &str, kinds: &mut BTreeSet<String>) {
    let code: String = source
        .lines()
        .map(|line| line.split("//").next().unwrap())
        .collect::<Vec<_>>()
        .join("\n");
    for block in code.split("#[serde(tag = \"kind\"").skip(1) {
        let body = &block[block.find('{').unwrap() + 1..];
        let mut depth = 0;
        let mut word = String::new();
        for c in body.chars() {
            if depth == 0 && (c.is_alphanumeric() || c == '_') {
                word.push(c);
                continue;
            }
            if depth == 0 && word.starts_with(|w: char| w.is_ascii_uppercase()) {
                kinds.insert(snake(&word));
            }
            word.clear();
            match c {
                '{' | '(' => depth += 1,
                '}' | ')' if depth == 0 => break,
                '}' | ')' => depth -= 1,
                _ => {}
            }
        }
    }
}

/// Kinds matched by string in the dispatcher before any enum parses the packet: `kind["kind"] == "x"`
/// and `Some("a" | "b")` or `Some(name @ ("a" | "b"))` patterns tested against `kind["kind"].as_str()`.
fn literal_kinds(source: &str, kinds: &mut BTreeSet<String>) {
    let receiver = "kind[\"kind\"].as_str()";
    let mut add = |list: &str| {
        for kind in list.split('"').skip(1).step_by(2) {
            if !kind.is_empty() && kind.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                kinds.insert(kind.to_owned());
            }
        }
    };
    for (at, marker) in source.match_indices("kind\"] == \"") {
        let rest = &source[at + marker.len() - 1..];
        add(&rest[..rest[1..].find('"').unwrap() + 2]);
    }
    for (at, marker) in source.match_indices("Some(") {
        let rest = &source[at + marker.len()..];
        let mut depth = 1;
        let Some((end, _)) = rest.char_indices().find(|&(_, c)| {
            depth += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            depth == 0
        }) else {
            continue;
        };
        // The pattern belongs to the packet's kind when that kind is the matched value, before
        // (`match kind["kind"].as_str() { Some(..) =>`) or after (`if let Some(..) = kind["kind"]...`).
        let before = source[..at].rfind(".as_str()").map(|e| &source[..e + 9]);
        let after = &rest[end + 1..rest.len().min(end + 80)];
        if before.is_some_and(|b| b.ends_with(receiver))
            || after.trim_start().starts_with('=') && after.contains(receiver)
        {
            add(&rest[..end]);
        }
    }
}

fn accepted() -> BTreeSet<String> {
    let mut kinds = BTreeSet::new();
    for path in ENUMS {
        enum_kinds(&fs::read_to_string(path).unwrap(), &mut kinds);
    }
    literal_kinds(
        &fs::read_to_string("src/ui/dispatch.rs").unwrap(),
        &mut kinds,
    );
    kinds
}

#[test]
fn every_accepted_request_kind_is_covered_or_exempted() {
    let inventory: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("tests/e2e/coverage.json").unwrap()).unwrap();
    // Entries outside "kinds" would be silently ignored.
    let top: Vec<_> = inventory.as_object().unwrap().keys().cloned().collect();
    assert_eq!(
        top,
        ["kinds", "note"],
        "coverage.json holds only note and kinds"
    );
    let listed = inventory["kinds"].as_object().unwrap();
    let accepted = accepted();
    let missing: Vec<_> = accepted
        .iter()
        .filter(|k| !listed.contains_key(*k))
        .collect();
    assert!(
        missing.is_empty(),
        "add to tests/e2e/coverage.json: {missing:?}"
    );
    let stale: Vec<_> = listed.keys().filter(|k| !accepted.contains(*k)).collect();
    assert!(stale.is_empty(), "no longer accepted, remove: {stale:?}");
    for (kind, entry) in listed {
        let given = ["step", "exempt", "planned"]
            .iter()
            .filter(|key| entry[**key].as_str().is_some_and(|v| !v.trim().is_empty()))
            .count();
        assert_eq!(
            given, 1,
            "{kind}: give exactly one of step, exempt (a reason) or planned (a scenario)"
        );
    }
}

#[test]
fn the_extractor_reads_nested_variants_once() {
    let mut kinds = BTreeSet::new();
    enum_kinds(
        "#[serde(tag = \"kind\", rename_all = \"snake_case\")]\nenum R {\n    /// See GitHub DD-1.\n    SaveGoal { goal: Option<String> },\n    Home {},\n    Act(Inner),\n}\nenum Other { NotThis {} }",
        &mut kinds,
    );
    assert_eq!(
        kinds.into_iter().collect::<Vec<_>>(),
        ["act", "home", "save_goal"]
    );
}

#[test]
fn the_extractor_reads_kind_literals_only() {
    let mut kinds = BTreeSet::new();
    literal_kinds(
        "if kind[\"kind\"] == \"close_window\" {}\nmatch kind[\"kind\"].as_str() { Some(\"a_b\" | \"c\") => {} }\nif let Some(u @ (\"d\" | \"e\")) =\n    kind[\"kind\"].as_str() {}\nmatch lang.as_str() { Some(\"en\") => {} }",
        &mut kinds,
    );
    assert_eq!(
        kinds.into_iter().collect::<Vec<_>>(),
        ["a_b", "c", "close_window", "d", "e"]
    );
}
