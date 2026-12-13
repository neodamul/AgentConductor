//! Semantic checks for links that a well-formed identifier alone cannot guarantee.
fn row<'a>(doc: &'a str, requirement: &str) -> &'a str {
    doc.lines()
        .find(|line| line.starts_with(&format!("| {requirement} ")))
        .unwrap_or_else(|| panic!("missing {requirement}"))
}

#[test]
fn plans_separate_size_from_parallelism() {
    let scenario = include_str!("../docs/04-usecases.md")
        .split("## UC-02 ")
        .nth(1)
        .unwrap()
        .split("\n## ")
        .next()
        .unwrap();
    assert!(scenario.contains("1–12 tasks"));
    assert!(scenario.contains("up to three ready tasks"));
}

#[test]
fn messenger_and_metadata_scenarios_are_discoverable() {
    let matrix = include_str!("../docs/README.md");
    for (r, ids) in [
        (
            "R-43",
            &["UC-61", "UC-63", "QAS-66", "QAS-68", "DD-79", "DD-81"][..],
        ),
        ("R-78", &["QAS-76", "NFR-05"]),
        ("R-80", &["QAS-76", "NFR-05"]),
    ] {
        let record = row(matrix, r);
        for id in ids {
            assert!(
                record.split([',', ' ', '|']).any(|token| token == *id),
                "{r} lacks {id}"
            );
        }
    }
}

#[test]
fn cli_evidence_exercises_behavior() {
    let record = include_str!("../docs/14-architecture-verification.md");
    for (r, suite) in [
        ("R-01", "quota.rs"),
        ("R-02", "process.rs"),
        ("R-03", "profile_persistence.rs"),
        ("R-18", "recovery.rs"),
    ] {
        assert!(
            row(record, r).contains(&format!("`{suite}`")),
            "{r} lacks {suite}"
        );
    }
}

#[test]
fn resource_targets_use_the_platform_metric() {
    for text in [
        include_str!("../docs/01-requirements.md"),
        include_str!("../docs/04b-functional-nonfunctional-analysis.md"),
        include_str!("../docs/05-qas.md"),
    ] {
        assert!(!text.to_lowercase().contains("core rss <"));
        assert!(text.contains("physical footprint"));
    }
}
