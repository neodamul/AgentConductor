use std::io::Read;

pub(super) fn plan() {
    // DD-62 fixture: analysis plus two ordered phases.
    let mut prompt = String::new();
    std::io::stdin().read_to_string(&mut prompt).unwrap();
    if prompt.contains("Re-plan ONLY Phase 02-docs ") {
        println!(
            r#"{{"type":"result","payload":{{"tasks":[{{"id":"c","agent":"mock","prompt":"three.txt","paths":["three.txt"],"depends_on":[],"test_command":["git","diff","--check","--","three.txt"]}}]}}}}"#
        );
        return;
    }
    assert!(prompt.contains("\"phases\""), "phased planning prompt");
    let task = |id: &str, path: &str| {
        format!(
            "{{\"id\":\"{id}\",\"agent\":\"mock\",\"prompt\":\"{path}\",\"paths\":[\"{path}\"],\"depends_on\":[],\"test_command\":[\"git\",\"diff\",\"--check\"]}}"
        )
    };
    println!(
        "{{\"type\":\"result\",\"payload\":{{\"analysis\":\"# Analysis\\nCurrent state\",\"phases\":[{{\"id\":\"01-core\",\"name\":\"core\",\"tasks\":[{},{}]}},{{\"id\":\"02-docs\",\"name\":\"docs\",\"tasks\":[{}]}}]}}}}",
        task("a", "one.txt"),
        task("b", "two.txt"),
        task("c", "three.txt")
    );
}
