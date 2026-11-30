# Fallback reasons in Activity

Source: [GitHub #1119](https://github.com/neodamul/AgentConductor/issues/1119), DD-43 and DD-177.

Automatic quota transfers record the source agent, target agent, trigger, and
restriction reason, source, and reset timestamp. A completed cooperative handoff
can supply the worker's completed acknowledgment reason from the same task,
attempt, agent, and session. The task and coordinator timelines project that
audit record and show the transition with a localized reason and reset time.
Older records retain their generic handoff text. Transfer policy, ownership,
consent, and scope checks stay in the scheduler.
