# Coordinator account fallback

Issue #1137 extends the account fallback configured on an Agent Profile to planning, workspace chat, review, and verification judgments. AgentConductor chooses the acting profile per call. It does not rewrite the Goal, plan, configured coordinator, or the operator's approval.

The router checks recorded restrictions by quota group. It skips restricted or unusable candidates and stops at the first repeated profile. An actual restriction from a CLI can trigger a fresh invocation after the prior process releases ownership. Known reset times expire, and a newer available quota observation supersedes an older CLI restriction. Chat and Room Activity show the acting profile and the switching reason.

DD-232 classifies CLI failures before routing. Transport and account restrictions can use the reviewed fallback chain. Authentication requires operator action and retains the original CLI output for diagnosis. Store reset times only when the CLI provides a structured timestamp or a time with an explicit offset. See the [failure catalog](../../docs/agent-cli-errors.md).

See the [implementation plan](../../docs/07-implementation-plan.md) and [design decisions](../../docs/06-design-decisions.md).
