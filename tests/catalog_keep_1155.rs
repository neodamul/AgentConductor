//! GitHub #1155: a save that carries a stale client draft never restores an older model catalog.
use agentconductor::ui::setup::Startup;
use serde_json::{Value, json};
fn snapshot(s: &Startup) -> Value {
    s.dispatch(br#"{"kind":"snapshot"}"#).unwrap()
}
fn call(s: &Startup, mut p: Value) -> Result<Value, String> {
    p["revision"] = snapshot(s)["revision"].clone();
    s.dispatch(p.to_string().as_bytes())
}
fn catalog(at: i64, models: &[&str]) -> Value {
    json!({"models":models,"source":"fixture","queried_at":at,"cli_version":format!("fixture {at}")})
}
fn stored(s: &Startup) -> Value {
    snapshot(s)["config"]["profiles"][0]["catalog"].clone()
}
#[test]
fn a_stale_draft_save_keeps_the_newer_catalog() {
    let root = std::env::temp_dir().join(format!("ac-1155-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let s = Startup::open(
        &root.join("workspace"),
        std::path::Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    let old = json!([{"id":"codex","parser":"opencode","executable":"fixture-cli","args":[],"catalog":catalog(100,&["old-model"])}]);
    call(&s, json!({"kind":"save","config":{"profiles":old,"coordinator":"codex","goal":"","repository":""}})).unwrap();
    // The backend learns a newer catalog (as a finished discovery does).
    call(
        &s,
        json!({"kind":"catalog","agent":"codex","catalog":catalog(200,&["old-model","new-model"])}),
    )
    .unwrap();
    assert_eq!(stored(&s)["queried_at"], 200);
    // The page saves its draft, which still has the older catalog.
    let mut config = snapshot(&s)["config"].clone();
    config["profiles"] = old.clone();
    config["name"] = "edited while models refreshed".into();
    call(&s, json!({"kind":"save","config":config})).unwrap();
    assert_eq!(
        stored(&s)["models"],
        json!(["old-model", "new-model"]),
        "a stale save keeps the newer catalog"
    );
    assert_eq!(
        snapshot(&s)["config"]["name"],
        "edited while models refreshed",
        "the rest of the save applies"
    );
    call(
        &s,
        json!({"kind":"save_profiles","profiles":old,"renames":{}}),
    )
    .unwrap();
    assert_eq!(stored(&s)["queried_at"], 200, "save_profiles keeps it too");
    // A newer catalog sent by the page is still accepted.
    let mut config = snapshot(&s)["config"].clone();
    config["profiles"][0]["catalog"] = catalog(300, &["newest-model"]);
    call(&s, json!({"kind":"save","config":config})).unwrap();
    assert_eq!(stored(&s)["models"], json!(["newest-model"]));
    drop(s);
    std::fs::remove_dir_all(root).unwrap();
}
