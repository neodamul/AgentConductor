//! e2e walkthrough (#1317): the planner mock also answers the coordinator's one-shot requests.

/// Prints the answer for a chat or Optimize goal prompt; false for a planning prompt.
pub fn answer(prompt: &str) -> bool {
    let payload = if prompt.contains("answering the operator's questions") {
        r#"{"answer":"Three tasks. See [the guide](https://docs.e2e.invalid/guide)."}"#
    } else if prompt.contains(r#""task":"select""#) {
        // The MCP step's one reference, read from the "docs" server tests/support/mcp_server.py serves.
        r#"{"selection":{"action":"read","server":"docs","tool":"jira_get_issue","arguments":{"issue_key":"E2E-1"}}}"#
    } else if prompt.contains(r#""task":"summarize""#) {
        r#"{"summary":"Use single-use refresh tokens; replay is rejected."}"#
    } else if prompt.contains("Review the frozen evidence")
        && prompt.contains("widen task-0")
        && first("amended")
    {
        // The amendment step's first review widens task-0's scope once; later reviews fall through.
        r#"{"verdict":"revise","summary":"task-0 also owns its notes","evidence":["agent:task-0"],"revisions":[{"task":"task-0","feedback":"Also write notes.txt","add_paths":["notes.txt"]}]}"#
    } else if prompt.contains("## Goal to rewrite") {
        r#"{"optimized":"Create one.txt, two.txt and three.txt, each with one line.","changes":["Named the files"],"questions":[]}"#
    } else {
        return false;
    };
    println!(r#"{{"type":"result","payload":{payload}}}"#);
    true
}

/// True the first time `name` is asked for in this e2e run (a marker under MOCK_MARKERS).
fn first(name: &str) -> bool {
    let Ok(dir) = std::env::var("MOCK_MARKERS") else {
        return false;
    };
    let marker = std::path::Path::new(&dir).join(name);
    !marker.exists() && std::fs::write(marker, "yes").is_ok()
}
