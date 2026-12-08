use agentconductor::ui::Room;
use serde_json::json;
use std::path::Path;

#[test]
fn native_room_rejects_invalid_batches_and_requests_without_opening_links() {
    let root = std::env::temp_dir().join(format!(
        "ac-room-boundaries-{}",
        agentconductor::native_guard::session_id().unwrap()
    ));
    let room = Room::startup(&root, Path::new(env!("CARGO_BIN_EXE_agentconductor"))).unwrap();
    let dispatch = |request: serde_json::Value| room.dispatch(request.to_string().as_bytes());
    assert!(room.dispatch(&vec![b"x"[0]; 64 * 1024 + 1]).is_err());
    assert!(room.dispatch(b"{malformed").is_err());
    for texts in [
        json!([]),
        json!(vec!["text"; 17]),
        json!("not-an-array"),
        json!([1]),
    ] {
        assert!(dispatch(json!({"kind":"render_markdown","texts":texts})).is_err());
    }
    let rendered =
        dispatch(json!({"kind":"render_markdown","texts":["**bold**", "plain"]})).unwrap();
    assert_eq!(rendered["html"].as_array().unwrap().len(), 2);
    assert!(
        rendered["html"][0]
            .as_str()
            .unwrap()
            .contains("<strong>bold</strong>")
    );
    assert!(dispatch(json!({"kind":"manual_document","language":"unknown"})).is_err());
    assert!(dispatch(json!({"kind":"mcp_source_suggestions"})).is_err());
    assert!(dispatch(json!({"kind":"open_chat_link","url":"javascript:alert(1)"})).is_err());
    drop(room);
    std::fs::remove_dir_all(root).unwrap();
}
