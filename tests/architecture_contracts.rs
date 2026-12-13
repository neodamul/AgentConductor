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
