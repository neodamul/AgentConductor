use super::*;
use serde_json::json;

#[test]
fn http_responses_enforce_status_session_and_incremental_boundaries() {
    let id = json!(7);
    assert!(
        decode(b"HTTP/1.1 200 OK\r\nContent", Some(&id), false)
            .unwrap()
            .is_none()
    );
    assert!(
        decode(b"HTTP/1.1 200 OK\r\n\r\n{\"id\":", Some(&id), false)
            .unwrap()
            .is_none()
    );
    assert!(decode(b"HTTP/1.1 200 OK\r\n\r\n\xff", Some(&id), false).is_err());
    for status in [
        "301 Moved",
        "400 Bad",
        "401 Unauthorized",
        "403 Forbidden",
        "500 Error",
    ] {
        let wire = format!("HTTP/1.1 {status}\r\n\r\n{{}}");
        assert!(
            decode(wire.as_bytes(), Some(&id), false).is_err(),
            "{status}"
        );
    }
    let wire = format!(
        "HTTP/1.1 200 OK\r\nMcp-Session-Id: {}\r\n\r\n{{}}",
        "x".repeat(257)
    );
    assert!(decode(wire.as_bytes(), Some(&id), false).is_err());
    let long_header = format!("HTTP/1.1 200 OK\r\nX: {}\r\n\r\n{{}}", "x".repeat(8193));
    assert!(decode(long_header.as_bytes(), Some(&id), false).is_err());

    let wire = b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nmcp-session-id: session-1\r\n\r\n{\"id\":7,\"result\":{}}";
    let (body, session) = decode(wire, Some(&id), false).unwrap().unwrap();
    assert_eq!(body.unwrap()["id"], id);
    assert_eq!(session.as_deref(), Some("session-1"));
    assert!(decode(b"HTTP/1.1 200 OK\r\n\r\n{bad}", Some(&id), false).is_err());
}

#[test]
fn sse_only_returns_complete_matching_events_and_notifications_require_202() {
    let id = json!(7);
    let header = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n";
    let partial = format!("{header}data: {{\"id\":7}}");
    assert!(
        decode(partial.as_bytes(), Some(&id), false)
            .unwrap()
            .is_none()
    );
    let valid = format!("{header}data: {{\"id\":4}}\n\ndata: {{\"id\":7,\"result\":{{}}}}\n\n");
    assert_eq!(
        decode(valid.as_bytes(), Some(&id), false)
            .unwrap()
            .unwrap()
            .0
            .unwrap()["id"],
        id
    );
    let invalid = format!("{header}data: not-json\n\n");
    assert!(decode(invalid.as_bytes(), Some(&id), false).is_err());
    assert!(decode(b"HTTP/1.1 200 OK\r\n\r\n", None, false).is_err());
    assert!(
        decode(b"HTTP/1.1 202 Accepted\r\n\r\n", None, false)
            .unwrap()
            .is_some()
    );
    for code in [
        "200 OK",
        "202 Accepted",
        "204 No Content",
        "405 Method Not Allowed",
    ] {
        assert!(
            decode(
                format!("HTTP/1.1 {code}\r\n\r\n").as_bytes(),
                Some(&id),
                true
            )
            .unwrap()
            .is_some()
        );
    }
    assert!(decode(b"HTTP/1.1 500 Error\r\n\r\n", Some(&id), true).is_err());
}

#[test]
fn curl_configuration_escapes_control_characters_and_quotes() {
    assert_eq!(quoted("a\\b\"c\nd\re"), "\"a\\\\b\\\"c\\nd\\re\"");
}
