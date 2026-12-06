# Fallback reasons in Activity

Source: [GitHub #1119](https://github.com/neodamul/AgentConductor/issues/1119), DD-43 and DD-177.

Automatic quota transfers record the source agent, target agent, trigger, and
restriction reason, source, and reset timestamp. A completed cooperative handoff
can supply the worker's completed acknowledgment reason from the same task,
attempt, agent, and session. The task and coordinator timelines project that
audit record and show the transition with a localized reason and reset time.
An unreachable endpoint uses a separate restriction source (#1192). Workers
accept transport evidence from structured errors and from custom CLI output on
failure. After the configured consecutive retry threshold, AgentConductor stops
the owned worker and waits for ownership to clear before switching. Activity
labels the endpoint failure without showing endpoint details. Without a reviewed
fallback, the task fails with instructions to start the endpoint or switch
agent or model.

When a later attempt completes, keep the earlier error as audit evidence and
show it under Earlier reports. The pinned task report shows the newest review
or a neutral completion report, so an old endpoint failure does not ask the
operator to intervene after recovery (#1195). A current failure still uses the
error tone.

Older records retain their generic handoff text. Transfer policy, ownership,
consent, and scope checks stay in the scheduler.
