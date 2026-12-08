//! #1219: the activity-log detail switch is a Settings value; on by default, saved and returned with Settings.
use agentconductor::ui::Room;
use serde_json::json;
#[path = "support/workflow.rs"]
mod support;
#[path = "support/env.rs"]
mod test_env;

#[test]
fn settings_save_the_activity_detail_switch() {
    let (root, _) = support::setup("shared");
    let mut env = test_env::lock();
    env.set("HOME", root.join("home"));
    env.set("USERPROFILE", root.join("home"));
    let room = Room::startup(
        &root.join("desktop"),
        std::path::Path::new(env!("CARGO_BIN_EXE_agentconductor")),
    )
    .unwrap();
    let send = |value: serde_json::Value| room.dispatch(value.to_string().as_bytes()).unwrap();
    assert_eq!(
        send(json!({"kind":"update_settings"}))["activity_details"],
        true
    );
    let off = send(json!({"kind":"set_update_settings","repository":"","activity_details":false}));
    assert_eq!(off["activity_details"], false);
    assert_eq!(
        send(json!({"kind":"update_settings"}))["activity_details"],
        false
    );
    // A save without the field (older page) keeps the stored choice.
    let kept = send(json!({"kind":"set_update_settings","repository":""}));
    assert_eq!(kept["activity_details"], false);
    let on = send(json!({"kind":"set_update_settings","repository":"","activity_details":true}));
    assert_eq!(on["activity_details"], true);
}
