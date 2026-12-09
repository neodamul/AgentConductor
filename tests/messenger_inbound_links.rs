use agentconductor::messenger::{self, inbound};

#[test]
fn missing_disabled_and_invalid_messenger_links_never_apply_a_decision() {
    use std::fs;
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    fs::create_dir(&root).unwrap();
    let run = root.join("run");
    fs::create_dir(&run).unwrap();
    let mut called = 0;
    let mut apply = |_: &str, _: bool| {
        called += 1;
        Ok(())
    };
    assert_eq!(
        inbound::poll_once(&run, &mut apply).unwrap(),
        inbound::Outcome::default()
    );
    let link = messenger::link_path(&run);
    fs::write(&link, "{invalid").unwrap();
    assert!(inbound::poll_once(&run, &mut apply).is_err());
    fs::write(
        &link,
        serde_json::json!({"settings":{"enabled":false,"decisions":true}}).to_string(),
    )
    .unwrap();
    assert_eq!(
        inbound::poll_once(&run, &mut apply).unwrap(),
        inbound::Outcome::default()
    );
    fs::write(
        &link,
        serde_json::json!({"settings":{"enabled":true,"decisions":false}}).to_string(),
    )
    .unwrap();
    assert_eq!(
        inbound::poll_once(&run, &mut apply).unwrap(),
        inbound::Outcome::default()
    );
    assert_eq!(called, 0);
    assert!(!run.join("state.sqlite").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn enabled_messenger_with_no_pending_requests_does_not_contact_network() {
    use std::fs;
    let root = std::env::temp_dir().join(agentconductor::native_guard::session_id().unwrap());
    let run = root.join("run");
    fs::create_dir_all(&run).unwrap();
    agentconductor::gates::Ledger::open(&run.join("state.sqlite")).unwrap();
    fs::write(
        messenger::link_path(&run),
        serde_json::json!({"settings":{"enabled":true,"decisions":true},"workspace":root})
            .to_string(),
    )
    .unwrap();
    let mut apply = |_: &str, _: bool| -> Result<(), String> {
        panic!("no decision should be applied");
    };
    let outcome = inbound::poll_once(&run, &mut apply).unwrap();
    assert_eq!(outcome, inbound::Outcome::default());
    assert!(!run.with_file_name("run.messenger-inbound.json").exists());
    fs::remove_dir_all(root).unwrap();
}
