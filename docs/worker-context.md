# How context reaches worker CLI sessions

This note covers how phase/task worker CLI sessions get context from earlier work, from
other agents and from the coordinator. It applies to every agent type (Claude, Codex,
OpenCode, custom CLIs) and to sessions that run at the same time.

## Summary

The app sits in the middle of everything. Worker CLIs never talk to each other. Each one
is a separate process that sees only two things:

- the prompt file the app writes for it when it starts (`prompt.txt` in the task's
  artifact directory);
- its working directory (a worktree or the shared folder).

Content moves between tasks along two paths only:

1. **Dependency → dependent.** A dependency's snapshot commit and files reach the tasks
   that depend on it.
2. **Review → next attempt.** Coordinator review feedback and lessons reach the next
   attempt of a task.

Sessions that run at the same time have no live channel to each other.

## Concurrency

The scheduler (`src/workflow/scheduler.rs`) starts a task once all of these hold:

- every `depends_on` task is completed;
- its agent has fewer running tasks than `max_sessions` (default 3, allowed range 1–3);
- the agent's quota key has no account restriction and no task waiting for
  availability.

Some tasks still run one at a time:

- A task holding an approved tool request runs alone, after the other parallel work
  has drained.
- A task that resumes a session ID does not start while another running task of the
  same parser and quota key holds that ID.

Concurrent tasks therefore never depend on each other. The planner gives each task its
own owned paths, which must not overlap.

How often this happens in practice:

- Real plans usually chain tasks with `depends_on`, so they mostly run in sequence.
- The e2e mock planner (`tests/support/mock_agent.rs`) emits three independent `mock`
  tasks, so e2e runs exercise three concurrent sessions.

## What the prompt carries

`src/workflow/execution/worker.rs` assembles the prompt once, when the attempt starts.
It contains these sections:

| Section | Source | Notes |
|---|---|---|
| Task text, owned paths, verification command | plan task | The expected test outcome is stated (TDD Red or success). |
| Declared dependency evidence | `report.dependencies` (`DependencyContext`) | Task ID, attempt, snapshot commit, paths and artifact directory of each dependency, as JSON of at most 16 KiB. These are pointers: the worker is told to inspect the files. |
| Latest human review feedback | `report.feedback` | Coordinator or human revision text for this task. |
| Prior unfinished checkpoint rework | `report.checkpoint_context` | Only after an interrupted checkpoint_v1 unit. |
| Reviewed task-scoped lessons | `knowledge::context` | Only lessons whose source fingerprints still match. |
| Step lessons | `step_lessons::prompt_section` | Lessons from coordinator revisions and scope recovery. They come from this run, from other runs of the same workspace, and from lessons the coordinator promoted to every workspace (#1343). Bounded to 4096 bytes, newest first. |
| Coordination contract | `cooperative::prompt::context` | Local Rust or agentmemory transport; tools stay optional. |

Every context section is labelled as evidence, never as tool or merge permission.

The prompt is a snapshot. A lesson recorded while a session runs reaches only sessions
that start later.

## What the working directory carries

- **Worktree mode.** Each task gets its own worktree. Before the first attempt,
  `prepare_dependencies` (`src/workflow/execution.rs`) merges every dependency's snapshot
  commit into it, so the task starts on top of its dependencies' files.
- **Retry with changed dependencies.** The partial work is snapshotted, a fresh
  workspace is prepared, and the evidence of that move is recorded.
- **Folder mode.** All tasks share one folder. Owned paths keep them apart. History is
  managed by the app, outside the folder.

Concurrent tasks cannot see each other's changes until phase integration combines the
candidates. The coordinator then reviews the combined result. Its revisions flow back as
feedback and step lessons for the next attempt.

## Across agents

- All agents receive context the same way: as prompt text and files. Nothing depends on
  the provider.
- Conversation sessions are not shared between agents. A session is resumed only by the
  same parser on the same quota key, and never by two running tasks at once.

## Checkpoint directives

Agents registered as `checkpoint_v1` (`src/cooperative.rs`, see
[11-cooperative-checkpoints.md](11-cooperative-checkpoints.md)) poll the app's local
ledger while they run:

- They receive pause and handoff directives.
- They report progress.

These are control signals between the app and one worker. They are not a content channel
between workers. With the agentmemory transport the app still owns delivery, and a signal
never grants permission.

## Not shared

- Live output of a concurrently running session.
- CLI conversation history between different agents or quota accounts.
- Anything a worker writes outside its owned paths.
- Lessons recorded after a session started.
