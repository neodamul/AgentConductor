//! GitHub #1312 (D1, D3): the UI walkthrough harness stays in the repository but out of release
//! builds, and no CI workflow runs the walkthrough.
use std::fs;

#[test]
fn the_e2e_feature_is_off_by_default_and_unused_by_ci() {
    let cargo = fs::read_to_string("Cargo.toml").unwrap();
    let features = cargo
        .split("[features]")
        .nth(1)
        .expect("Cargo.toml declares the e2e feature")
        .split("\n[")
        .next()
        .unwrap();
    assert!(features.lines().any(|line| line.trim() == "e2e = []"));
    assert!(
        !features
            .lines()
            .any(|line| line.trim_start().starts_with("default")),
        "a default feature set could turn the harness on in release builds"
    );
    for entry in fs::read_dir(".github/workflows").unwrap() {
        let path = entry.unwrap().path();
        let workflow = fs::read_to_string(&path).unwrap();
        for forbidden in ["--features", "--all-features", "tests/e2e"] {
            assert!(
                !workflow.contains(forbidden),
                "{} uses {forbidden}",
                path.display()
            );
        }
    }
}

#[test]
fn the_release_binary_has_no_harness_command() {
    let commands = fs::read_to_string("src/commands/memory_ui.rs").unwrap();
    let at = commands.find("\"ui-harness\"").expect("harness command");
    let before = &commands[..at];
    let gate = before
        .rfind("#[cfg(feature = \"e2e\")]")
        .expect("feature gate");
    assert!(
        !before[gate..].contains("=> Some("),
        "the e2e gate must sit directly on the ui-harness arm"
    );
    let ui = fs::read_to_string("src/ui.rs")
        .unwrap()
        .replace("\r\n", "\n");
    assert!(ui.contains("#[cfg(feature = \"e2e\")]\npub mod harness;"));
}
