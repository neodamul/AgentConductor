use agentconductor::messenger::{self, Settings, inbound};
use std::fs;

#[test]
fn missing_disabled_or_empty_inbound_configuration_never_grants_permission() {
    let root = std::env::temp_dir().join(format!(
        "ac-inbound-boundary-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    let workspace = root.join("workspace");
    let run = root.join("run");
    fs::create_dir_all(&workspace).unwrap();
    fs::create_dir(&run).unwrap();
    let mut calls = 0;
    let mut decide = |_: &str, _: bool| {
        calls += 1;
        Ok(())
    };
    assert_eq!(
        inbound::poll_once(&run, &mut decide).unwrap(),
        inbound::Outcome::default()
    );

    fs::write(messenger::link_path(&run), "{invalid").unwrap();
    assert!(inbound::poll_once(&run, &mut decide).is_err());
    let mut settings = Settings::default();
    messenger::link_run(&run, &workspace, "Team", "private goal", &settings).unwrap();
    assert_eq!(
        inbound::poll_once(&run, &mut decide).unwrap(),
        inbound::Outcome::default()
    );
    settings.enabled = true;
    messenger::link_run(&run, &workspace, "Team", "private goal", &settings).unwrap();
    assert_eq!(
        inbound::poll_once(&run, &mut decide).unwrap(),
        inbound::Outcome::default()
    );
    assert!(!run.join("state.sqlite").exists());

    settings.decisions = true;
    messenger::link_run(&run, &workspace, "Team", "private goal", &settings).unwrap();
    assert_eq!(
        inbound::poll_once(&run, &mut decide).unwrap(),
        inbound::Outcome::default()
    );
    assert_eq!(calls, 0);
    assert!(!run.with_file_name("run.messenger-inbound.json").exists());
    fs::remove_dir_all(root).unwrap();
}
