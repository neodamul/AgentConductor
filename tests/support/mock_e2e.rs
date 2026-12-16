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
    } else if prompt.contains("## Goal to rewrite") {
        r#"{"optimized":"Create one.txt, two.txt and three.txt, each with one line.","changes":["Named the files"],"questions":[]}"#
    } else {
        return false;
    };
    println!(r#"{{"type":"result","payload":{payload}}}"#);
    true
}
