use super::*;
use serde_json::json;

#[test]
fn read_tool_selection_honors_explicit_annotations_before_name_heuristics() {
    for name in [
        "getIssue",
        "read_page",
        "list_results",
        "search",
        "fetchDocument",
        "query_db",
    ] {
        assert!(eligible(&json!({"name":name})), "{name}");
        assert!(
            !eligible(&json!({"name":name,"annotations":{"destructiveHint":true}})),
            "{name}"
        );
        assert!(
            !eligible(&json!({"name":name,"annotations":{"readOnlyHint":false}})),
            "{name}"
        );
    }
    assert!(!eligible(&json!({"name":"update_issue"})));
    assert!(eligible(
        &json!({"name":"inspect","annotations":{"readOnlyHint":true}})
    ));
}

#[test]
fn reference_matching_requires_a_complete_value_in_the_selected_arguments() {
    let args = json!({"request":{"id":123,"nested":[{"key":"ABC-123"},true]}});
    assert!(contains_id(&args, "123"));
    assert!(contains_id(&args, "ABC-123"));
    assert!(!contains_id(&args, "ABC"));
    assert!(!contains_id(&args, "true"));
    assert!(!contains_id(&json!(null), "null"));
}

#[test]
fn unicode_evidence_is_truncated_without_splitting_utf8_characters() {
    assert_eq!(bounded("한글 abc", 0), "");
    assert_eq!(bounded("한글 abc", 2), "");
    assert_eq!(bounded("한글 abc", 4), "한");
    assert_eq!(bounded("한글 abc", 100), "한글 abc");
}
