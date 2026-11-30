# Default Claude permission callbacks

Source: [GitHub #1123](https://github.com/neodamul/AgentConductor/issues/1123),
DD-131.

New standard Claude Code profiles use the pinned native permission callback.
Previously saved full-access profiles retain their explicit mode. The full-access
worker still verifies the effective mode before sending a task prompt. A
policy denial identifies the affected agent and the Room can open its editor so
the operator can select callbacks. No automatic permission-mode retry occurs.
