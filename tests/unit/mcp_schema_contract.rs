use super::*;
use serde_json::json;

#[test]
fn schema_validates_required_nested_arrays_enums_and_unexpected_fields() {
    let schema = json!({
        "type":"object","required":["issueKey","fields"],
        "additionalProperties":false,
        "properties":{
            "issueKey":{"type":"string"},
            "fields":{"type":"array","items":{"type":"string","enum":["summary","status"]}},
            "expand":{"type":"boolean"}
        }
    });
    let good = json!({"issueKey":"ABC-12","fields":["summary","status"],"expand":false});
    assert!(validate(&good, &schema, 0).is_ok());
    for (value, expected) in [
        (json!({"fields":[]}), "required"),
        (json!({"issueKey":12,"fields":[]}), "type"),
        (json!({"issueKey":"ABC-12","fields":["private"]}), "enum"),
        (
            json!({"issueKey":"ABC-12","fields":[],"write":true}),
            "unexpected",
        ),
        (json!({"issueKey":"ABC-12","fields":[12]}), "type"),
    ] {
        assert!(validate(&value, &schema, 0).unwrap_err().contains(expected));
    }
}

#[test]
fn schema_rejects_excessive_nesting_and_unsupported_types() {
    for (value, schema, depth) in [
        (json!({}), json!({}), 17),
        (json!({}), json!(false), 0),
        (json!("data"), json!({"type":"unknown"}), 0),
        (json!({}), json!({"required":[12]}), 0),
    ] {
        assert!(validate(&value, &schema, depth).is_err());
    }
    for (value, kind) in [
        (json!(2), "integer"),
        (json!(2.5), "number"),
        (json!(false), "boolean"),
        (json!(null), "null"),
        (json!([]), "array"),
    ] {
        assert!(validate(&value, &json!({"type":kind}), 0).is_ok());
    }
}
