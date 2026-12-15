# System features

| ID | Feature | Goal | MVP |
|---|---|---|---|
| SF-01 | Registered subprocess profiles and parsers | BG-01 | Included |
| SF-02 | Scoped plan (1–12 tasks, R-53) and dependency scheduler | BG-02 | Included |
| SF-03 | Shared workspace or optional worktrees, ownership, integration candidate | BG-02/03 | Included |
| SF-04 | Logs, results, diffs, test evidence, resume | BG-03 | Included |
| SF-05 | Dangerous-action controls, human approval, merge | BG-03 | Required; enforce provider/sandbox capabilities before execution |
| SF-06 | SQLite state, audit, recovery | BG-03 | Included |
| SF-07 | agentmemory, local wiki, lessons | BG-04 | Minimal integration |
| SF-08 | CLI status, review, approval list | BG-03/05 | CLI foundation verified; functional interaction UI remains required |
| SF-12 | License/SBOM, TDD verification and responsibility-based 300-line modules | BG-05 | Development/release procedures |

Automatic planning runs the coordinator CLI once to produce JSON, then validates it
in Rust. The coordinator reuses its login. Manual plans use the same validation path.

## Availability and session controls

- SF-09 (BG-07): Local persisted reset detection, manual scheduling, due-work execution, bounded retries, and low-idle-cost watch mode.
- SF-10 (BG-08): Multiple sessions per profile, active-session exclusion, account quota grouping, per-profile concurrency, and audited reassignment.
- SF-11 (BG-09): Native catalog discovery/import and per-task session model controls with approval invalidation.

### SF-18 — Native startup and exact-plan execution consent

Persist a versioned local agent registry and goal workspace, discover observed catalogs, generate read-only proposals, render editable task scopes/tests/models, and require the exact reviewed plan digest for execution. Retain coordinator ownership and logs across UI lifecycle. Trace: BG-09 / R-21.

### SF-19 Account quota summary

Normalize provider-reported quota windows with remaining percentage, reset timestamp and freshness; show independent windows and unavailable states in native agent summaries. Query metadata through the registered CLI without generation prompts or API-key setup.

### SF-20 Cross-platform build and release

Commit a Windows development handoff, execute platform build/test jobs, implement native Windows safety primitives and publish verified platform artifacts with checksums and notices.

### SF-21 Deterministic supervision and reviewed fallback policies

Separate process supervision from optional semantic AI review. Register per-agent fallback targets/models, validate their permission/account boundaries, retain durable restriction observations and transfer work only after active attempts drain. Non-steerable CLIs receive scoped next-attempt handoffs. Trace: BG-11.

### SF-22 Evidence-based team briefing

Generate a bounded local briefing across agents and sessions using task/attempt/process evidence and intermediate memory reports. Include observation timestamps, unresolved conflicts, approvals and next actions. An optional coordinator may verbalize the same factual bundle. Trace: BG-12.

### SF-23 Agent status indicators

Render deterministic status-to-light mapping directly from observed task/session state. Preserve selection and pulse continuity across polling. Trace: BG-12 / R-29.

### SF-24 Cooperative memory control channel

At declared checkpoints, capable CLI sessions publish intermediate reports and pull addressed directives from agentmemory. Local command identity, acknowledgment and task/process reconciliation make this channel auditable across agents. Trace: BG-11/BG-12 / R-27.

### SF-25 Live tool decision gate

Hold a guarded worker's pre-tool callback while an exact ledger request awaits a human decision; decide it transactionally from UI/CLI while the coordinator owns the run; consume an approval once in the same attempt; refuse only the call on rejection. Trace: BG-13 / R-30.

### SF-26 Isolated planning snapshot

Materialize the reviewed base's tracked files into a disposable directory outside the repository, run the coordinator there, discard it and verify the target workspace is unchanged. Trace: BG-13 / R-31.

### SF-27 Input-method-safe native forms

Preserve composition state and focused values during polling/re-rendering and keep UTF-8 Korean text intact end to end. Trace: BG-13 / R-32.

### SF-28 Workspace navigation and draft discard

A persistent titlebar action returns to the current run's Agent Room, and a discard action restores the last saved workspace and plan. Both are local view operations; discarding requires confirmation when edits exist. Trace: BG-09 / R-33.

### SF-29 Provider application icons

Resolve the installed desktop application for each built-in provider, render its icon as a bounded PNG data URL in UI snapshots and fall back to letter avatars. Trace: BG-14 / R-34.

### SF-30 Public product documentation

A concise README (introduction, screenshots, install, desktop walkthrough) and a complete user manual covering the desktop workflow, every CLI command, configuration and safety behavior, packaged with releases. Trace: BG-15 / R-36.

### SF-31 Manual plan authoring

Create an editable three-task plan draft in the workspace without launching a coordinator; reuse plan editing, validation, digest approval and repository-base binding. Trace: BG-16 / R-37.

### SF-32 Workspace settings and folder picker

A labeled settings section (goal, coordinator, repository with native folder picker, worktree option); saving does not require a repository. Trace: BG-17 / R-38.

### SF-33 Workspace menu

Current workspace shown in the title bar with a menu of recent workspaces, open folder and new workspace; switching happens in place under the one-window-per-workspace lease. Trace: BG-17 / R-39.

### SF-34 Workspace names and registry

Workspace name field above the goal; registry of named workspaces with create-by-name, open-saved (listing workspaces stored in `~/.agentconductor`), switch and remove-from-list. Trace: BG-17 / R-40.

### SF-35 Release change summaries

`CHANGELOG.md` holds one section per version tag; the release workflow publishes that section as the release notes and stops when it is missing. Trace: BG-10 / R-41.

### SF-36 Baseline commit prompt

Before planning, report repository cleanliness and changed files; on the operator's choice, commit all changes as the baseline and continue, or stop without changes. Trace: BG-13 / R-42. Untracked OS metadata files can be excluded locally instead (R-44).

### SF-37 Messenger connectors (planned)

A provider-neutral notification and decision channel with a Slack connector and a generic company-messenger connector (outgoing webhook plus signed inbound callbacks or polling), per-workspace channel mapping, redaction policy and linked approvers. Trace: BG-18 / R-43.

Keep notification preference writes independent of active jobs when all delivery credentials are unchanged (#1167).

### SF-38 Planning progress indicator

Job state with start time and log location; review area shows coordinator, elapsed time, ready notice with scroll, and failure reason. Trace: BG-12 / R-45.

### SF-39 Readable plan instructions

Sectioned, line-broken instruction format required from the planning coordinator in the goal's language; auto-growing instruction editor (minimum six rows). Trace: BG-13 / R-46.

### SF-40 Agent role rules

Workspace role table (planning = coordinator; verification, development, documentation, knowledge, testing → ordered registered agents, each with an optional observed model) passed to the planning coordinator; task `role` field; rule enforcement on generated plans; role shown in plan review; numbered steps 1 Workspace settings → 2 Agent roles → 3 Review the plan. Trace: BG-19 / R-47.

### SF-41 Immediate agent registry persistence

A dedicated, revision-checked request stores only the agent list, repairing the coordinator and role rules when an agent is removed. Trace: BG-09 / R-48.

### SF-42 Automatic model catalog preparation

Page-driven sequential discovery for built-in agents without a catalog while no plan proposal exists and nothing is unsaved; catalog preservation on save. Trace: BG-10 / R-49.

### SF-43 Workspace settings export/import

Versioned `agentconductor.workspace.json` written to a chosen folder (default: the repository); import from a folder with preview, local-state preservation and capability re-verification. Messenger activation, decision permission, approvers and Slack reply routing are reset on export and import so shared files cannot grant authority. Trace: BG-20 / R-52 / #523.

### SF-44 Variable-size plans and plan-document import

Plan validation for 1–12 tasks, coordinator prompt for the smallest disjoint split, add/remove task controls in review; **Read plan…** converts a chosen Markdown document through the read-only planning path with role rules. Trace: BG-02/BG-19 / R-53, R-54.

### SF-45 Slug work trees

Slug creation from goals (accumulating), per-slug folder tree in the repository's `.agentconductor/` (locally excluded from Git status) or the workspace data folder. Trace: BG-21 / R-55.

### SF-46 Phased planning and execution

Analysis document plus ordered phases of tasks from the coordinator; one run per phase; task files move task → verification → completed with the run's lifecycle. Trace: BG-21 / R-56.

### SF-47 Progress model and tree verification

Progress derived from file locations; workspace and export record the derived state; a verifier reports any disagreement. Trace: BG-21 / R-57.

### SF-48 Slug archives in export/import

Store-only `<slug>.zip` archives beside the settings JSON, listed with progress; import checks presence, names and contents before restoring. Trace: BG-20/BG-21 / R-58.

### SF-49 Plan rules file

`~/.agentconductor/plan-rules.md` (created with defaults, editable in the window), a workspace override in settings, and recursively discovered repository Markdown rules under `.agentconductor/plan-rules/`; rules are sent to the planning coordinator. Trace: BG-21 / R-59.

### SF-50 Passive Claude quota collection

Normalize owned `rate_limit_event` messages into quota snapshots during execution; display source, freshness, independent reset windows and unknown utilization. Claude Refresh checks retained observations without launching a worker. Trace: BG-22 / R-60.

### SF-51 Inline quota badges — Compact capacity badge beside paid agent names in workspace and Agent Room lists. Trace: R-61 / BG-22.

### SF-52 Configured MCP goal imports

OpenCode-compatible local/remote MCP registration in workspace settings, source bindings, goal-reference chips, previewed read-only import and source-linked planning. Trace: BG-23 / R-62.

### SF-53 Per-agent quota refresh and compact actions

Independent per-agent refresh deadlines, manual refresh icons and accessible agent action icons. Trace: R-63 / BG-22.


### SF-54 Compact plan-aware quota control

A single visual group contains slash-separated percentages on one line and the per-agent refresh button. Period labels stay in the tooltip. Provider plan metadata and window durations survive cache persistence. Trace: R-64 / BG-24.

### SF-55 Native agent preferences

Persist per-agent cadence, resolve executable paths through filesystem lookup, offer an OS file picker, and embed shared AC artwork in the native executable. Trace: R-67 / BG-25.

### SF-56 Provider-driven agent profile

Selecting a provider fills ID, resolved executable, arguments, input, permission, sessions and cadence from that provider's template; renaming an agent rewrites references (coordinator, roles, fallbacks). Trace: R-68 / BG-26.

### SF-57 Exhausted-quota reset time

The quota control appends the latest reset time among exhausted windows; the tooltip lists every window's reset. Trace: R-69 / BG-26.

### SF-58 Language setting and UI translation

A machine-wide preference (`~/.agentconductor/preferences.json`, `language`: `en` | `ko`) is embedded in the page at load; a Settings dialog changes it at runtime. Stable message IDs address language-specific JSON catalogs for interface text, placeholders, titles, aria-labels and native app diagnostics. Explicit bindings rerender on language changes; missing translations fall back to English. Trace: R-70 / BG-27.

### SF-59 On-demand fallback catalog

The fallback model select reflects the chosen fallback agent's catalog, queues one model fetch when missing and refreshes in place. Trace: R-71 / BG-26.


### SF-60 Windows provider metadata parity
Resolve runnable Windows launchers, collect Claude /usage through a short-lived ConPTY session, retain existing Codex app-server collection and show original built-in provider badges when installed artwork is unavailable. Trace: BG-28.


### SF-61 Explicit operator model catalogs
Custom Models opens a compact ID editor with optional observed JSON import, explicit provenance and no subprocess/network query. Trace: BG-29.

SF-37 channel interface (#515 phase 1): Slack and the company webhook are implementations of one `Channel` contract with declared capabilities and a single registry; behavior and stored settings are unchanged (DD-228).

SF-37 phase 2: inbound decision channel by bounded polling (no public URL, no resident process): Slack `conversations.history` with a bot token, or a company relay returning HMAC-SHA256-signed decisions; linked approvers per workspace; decisions applied through the existing exact tool-decision path.

SF-46 amendment (R-74): automatic slug naming with Hangul romanization and uniqueness; no slug input.

### SF-62 Budget-aware quota normalization
Collect CLI-reported budgets independently of rolling usage windows, preserve scope, allocation, reset and provenance, and render remaining/allocated compactly. Trace: BG-30.


### SF-63 Native window ownership
Use an in-process AppKit picker on the main thread and Windows GUI subsystem with console-free subprocess creation. Trace: BG-31.


### SF-64 Separate directory settings from execution baseline validation
Validate selected directories at save time, and validate Git plus committed baseline only at planning entry. Quota does not depend on either. Trace: BG-32.


### SF-65 Asynchronous metadata lane
Separate foreground planning from a single metadata worker with a bounded queue, per-agent busy controls and nonblocking executable lookup. Trace: BG-33.


### SF-66 Empty baseline setup with explicit consent
Classify missing Git/HEAD, ask consent, create a truly empty commit with compare-and-set HEAD, preserve the index, audit locally and recheck existing file changes. Trace: BG-34.


### SF-67 Private folder snapshots and approved application
Copy a bounded source snapshot into the workspace, retain original-file fingerprints, reuse existing plan/execution/diff/test/approval machinery and apply only the approved candidate to the unchanged original. Trace: BG-35.


### SF-68 Static agent tools guide
A Settings dialog lists each tool with its purpose, prerequisites and exact install commands for Claude Code and Codex; the user manual mirrors it. Trace: BG-36.


### SF-69 Encoding-independent picker result
The Windows picker process writes the chosen path as UTF-8 without a byte-order mark, and the app strips any leading BOM and line ending before using it. Trace: BG-37.


### SF-70 Planning activity feedback
Planning-entry requests allow for the bounded folder copy; the snapshot carries the coordinator output's size and last write; the review area reports first output, recent output or two minutes of silence. Trace: BG-38.


### SF-71 Coordinator-proposed slug
Non-English goals start with a date placeholder; the planning prompt asks for an English snake_case slug, which is validated and replaces the placeholder when the plan is ready. Trace: BG-39.


### SF-72 Percentage allocation badge
The capacity badge shows reported remaining_percent, or remaining divided by a positive allocation, as N%/100%; otherwise —. Trace: BG-40.


### SF-73 Windows Claude collector working folder and blockers
The ConPTY collector passes an ordinary drive path as working directory and stops at trust or first-run screens with a specific message. Trace: BG-41.


### SF-74 Readable Windows project paths
Trace: R-87 -> BG-42 -> SF-74 -> UC-77 -> FR-72 -> QAS-83 -> DD-95.
Canonicalization must not expose extended drive/UNC prefixes in project fields. Preserve roots, Unicode and actual directory identity.


### SF-75 Reliable named workspace creation
Trace: R-88 -> BG-43 -> SF-75 -> UC-78 -> FR-73 -> QAS-84 -> DD-96.
Create by button or Enter; wait asynchronously for admitted metadata without losing input or starting repeated queries; failures leave the current workspace usable.


### SF-76 Delete an unwanted workspace
Trace: R-89 -> BG-44 -> SF-76 -> UC-79 -> FR-74 -> QAS-85 -> DD-97.
Confirm exact saved workspace name/path, refuse live or unknown execution, archive only app-owned workspace data and preserve project sources. The current workspace must be switched away first.


### SF-77 Register MCP servers in Settings
Trace: R-90 -> BG-45 -> SF-77 -> UC-80 -> FR-75 -> QAS-86 -> DD-98.
Settings registers arbitrary local/remote MCP servers in OpenCode format. Jira/Confluence document import is a separate optional binding, not the name of server registration.


### SF-78 Awaited profile saving with inline feedback
Trace: R-91 -> BG-46 -> SF-78 -> UC-81 -> FR-76/NFR-47 -> QAS-87 -> DD-99.
Edit Claude, choose Codex as fallback and press Use profile. Await the validated native save and close only after success. Invalid JSON, cycles, native/revision errors and an already admitted action leave the dialog open with a readable inline message. Save is asynchronous and deduplicated; private environment values remain unchanged. Profile execution changes invalidate an earlier plan approval.


### SF-79 Configurable signal transport and automatic local fallback
Workspace Settings selects Local Rust or agentmemory preferred independently of service availability. A Rust-owned durable inbox/outbox routes exact-session messages and retains delivery/acceptance evidence. A failed preferred memory transport can use the local adapter without duplicating execution. Expose configured preference, effective transport and a bounded failure reason. Remote recipients without a working authenticated route remain pending rather than being reported as locally delivered.
Trace: R-92 -> BG-47 -> SF-79 -> UC-82 -> FR-77/NFR-48 -> QAS-88 -> DD-100.


### SF-80 Read the running app version
Show the compile-time Cargo package version beside the AgentConductor title in both Workspace and Agent Room, using small readable text. Never hard-code a release number or query a server.
Trace: R-93 -> BG-48 -> SF-80 -> UC-83 -> FR-78 -> QAS-89 -> DD-101. Source: user request, 2026-10-12.


### SF-81 Bound and clear disposable caches
Automatically bound completed disposable metadata/catalog/query data and remove unused private snapshots when safe. Add Settings -> Clear cache with a preview of eligible paths/bytes and explicit confirmation that removed cache cannot be referenced afterward. Protect current/referenced/live/unknown data, workspace settings, project sources, reviewed plans, audit/diffs/tests and recovery evidence. No periodic cleanup daemon; reuse lifecycle boundaries and run manual scans off the UI thread.
Trace: R-94 -> BG-49 -> SF-81 -> UC-84 -> FR-79 -> QAS-90 -> DD-102. Source: user request, 2026-10-12.


### SF-82 Abandon a blocked planning workspace
Allow confirmed deletion of the current app-owned workspace after Generate plan fails or stalls. Offer Stop planning and delete: request cooperative cancellation, await owned-process quiescence and metadata settlement, then switch the same window to a fresh workspace and archive only the abandoned workspace app data. Never kill unrelated/reused PIDs or erase the project. Refusal must preserve the current workspace and expose the reason. Active implementation runs retain explicit Stop/recovery requirements.
Trace: R-95 -> BG-50 -> SF-82 -> UC-85 -> FR-80 -> QAS-91 -> DD-103. Source: user request, 2026-10-12.

### SF-83 Agents work inside the workspace sandbox; the coordinator decides beyond it
Agents coordinate and develop inside the plan without waiting on routine approvals. Work confined to the task workspace runs at once; a request reaching outside it (network, installs, history-changing Git, privilege, other processes, outside paths, secrets) is decided by the workspace coordinator , and a person is asked only when no coordinator can decide. The permission level is not chosen in the agent profile; it follows from the CLI. Time spent waiting for a decision does not count toward the task limit, and a task that times out can be resumed instead of failing.
Trace: R-96 -> BG-51 -> SF-83 -> UC-86 -> FR-81 -> QAS-92 -> DD-104. Source: user request, 2026-10-13.

### SF-84 Usage query accepts the Claude folder-trust prompt
Claude usage must load even when Claude first asks whether to trust the project folder. The usage query runs in a separate session with no tools, hooks or project settings, so it accepts the prompt automatically in both forms (Enter for the default choice, y for the screen-reader "Enter y/n:" form) at most twice, and stops with guidance instead of waiting for a timeout if Claude keeps asking.
Trace: R-97 -> BG-52 -> SF-84 -> UC-87 -> FR-82 -> QAS-93 -> DD-105. Source: user request, 2026-10-13.

### SF-85 Planning start and workspace naming feedback
Generate plan shows progress with elapsed time from the moment it is pressed, including while the project folder is copied before the coordinator starts. Saving workspace settings updates the titlebar name at once. Deleting the current workspace asks for the name of the fresh workspace that replaces it instead of always naming it "New workspace".
Trace: R-98 -> BG-53 -> SF-85 -> UC-88 -> FR-83 -> QAS-94 -> DD-106. Source: user request, 2026-10-13.

### SF-86 Run and task status at a glance
The Agent Room shows the run's current final state immediately: a run status banner with the state in bold colour, task progress and the last error, and a prominent Resume button whenever the run can continue. Task states (failed, completed, pending, waiting, running) are bold and colour-coded in the session heading and in the left session list. In the left list a failed task is red, a task waiting for a decision or tool request has a blinking border, pending tasks use a strong colour, and the Tool requests count turns red and blinks while requests wait.
Trace: R-99 -> BG-54 -> SF-86 -> UC-89 -> FR-84 -> QAS-95 -> DD-107. Source: user request, 2026-10-13.

### SF-87 Goal folders directly in the project folder
When a workspace has a project folder, each goal (slug) folder is created directly in it as <project>/<slug>/ (for example C:Templadderladder_and_priority_games) with its plan, phase, task, verification and completed folders, instead of <project>/.agentconductor/<slug>/. Goal folders in a former place, including the interim <project>/<workspace name>/<slug>/ of an earlier build that misread the request, move there when first used.
Trace: R-100 -> BG-55 -> SF-87 -> UC-90 -> FR-85 -> QAS-96 -> DD-108. Source: user request, 2026-10-13.

### SF-88 Agent CLI list is a master list
The registered agent CLI list is kept as a master list for the machine, not per workspace: deleting a workspace never removes agents, and every workspace opens with the master list. When a workspace refers to an agent the master list no longer has (planning coordinator or role assignments), the assignment is shown in red and can be reassigned; Generate plan stays disabled until every assignment refers to a listed agent.
Trace: R-101 -> BG-56 -> SF-88 -> UC-91 -> FR-86 -> QAS-97 -> DD-109. Source: user request, 2026-10-13.

### SF-89 Reorder agent cards
Agent CLI cards can be moved up and down with the mouse (drag and drop), with keyboard-accessible move controls as an alternative. The order is saved, and every agent selection list (planning coordinator, roles, fallback) follows the same order.
Trace: R-102 -> BG-57 -> SF-89 -> UC-92 -> FR-87 -> QAS-98 -> DD-110. Source: user request, 2026-10-13.

### SF-90 Readable file paths everywhere
Screens, error messages and notifications never show Windows extended-length path prefixes such as \\?\C:\Work\Temp or //?/C:/Work/Temp; paths read as C:\Work\Temp.
Trace: R-103 -> BG-58 -> SF-90 -> UC-93 -> FR-88 -> QAS-99 -> DD-111. Source: user request, 2026-10-13.

### SF-91 Activity tab reads like the CLI
The Activity tab shows agent output the way the CLI shows it: assistant messages as text, tool calls as a one-line action with its key input, tool results as short summaries and errors highlighted. Raw JSON is never shown there; it remains in the Raw logs tab.
Trace: R-104 -> BG-59 -> SF-91 -> UC-94 -> FR-89 -> QAS-100 -> DD-112. Source: user request, 2026-10-13.

### SF-92 Coordinator final step in the task list
The Agent Room task list shows the step the coordinator runs after the tasks, integration verification of the combined result, as its own entry with its status (pending, running, completed, failed) and which task tests failed, so a run that fails after every task completed shows why without opening other views.
Review eligible zero-exit Red integration evidence with the coordinator before opening the human approval gate.
Trace: R-105 -> BG-60 -> SF-92 -> UC-95 -> FR-90 -> QAS-101 -> DD-113. Source: user request, 2026-10-13.

### SF-93 Decide a live tool request from its window
When a tool request window opens while the run is working, Allow once and Deny are available at once, without closing the window with Decide later and deciding again from the Tool requests list.
Trace: R-106 -> BG-61 -> SF-93 -> UC-96 -> FR-91 -> QAS-102 -> DD-114. Source: user request, 2026-10-13.

### SF-94 Coordinator decides routine requests and records each decision
Simple decisions are made by the coordinator so the user is not asked often: it allows routine development requests, denies only publishing, outside-project changes, secret exposure or system changes, also for runs started before orchestration existed, and every decision is recorded with the request, the result, the reason and the time, visible in the task's Activity. Commands inside a workspace that itself lives under an app folder (such as ~/.agentconductor) are workspace commands.
Trace: R-107 -> BG-62 -> SF-94 -> UC-97 -> FR-92 -> QAS-103 -> DD-115. Source: user request, 2026-10-13.

### SF-95 Task list without account usage
The Agent Room task list does not show account usage badges or refresh buttons; account limits are shown in the inspector's Account capacity section.
Trace: R-108 -> BG-63 -> SF-95 -> UC-98 -> FR-93 -> QAS-104 -> DD-116. Source: user request, 2026-10-13.

### SF-96 The coordinator is selectable and shows its work; one name
The interface and documents use one name, coordinator, for the agent that plans, verifies the combined result and decides tool requests (previously also called orchestrator). In the Agent Room task list the coordinator entry is selected like a task: the center shows its heading, status and an updating Activity of its run steps, tool decisions and integration test results, and Raw logs show the integration test output, following the Agent room design (select on the left, progress in the center, evidence on the right).
Trace: R-109 -> BG-64 -> SF-96 -> UC-99 -> FR-94 -> QAS-105 -> DD-117. Source: user request, 2026-10-13.

### SF-97 Failure cause and the next action on a failed run
When a run fails, the status banner shows why (for an integration verification failure, the failed task and the first lines of its test output) and offers Fix with feedback, which selects the failed task and drafts a direction with the failure output for the user to review and send; sending it reruns the task and repeats verification.
Trace: R-110 -> BG-65 -> SF-97 -> UC-100 -> FR-95 -> QAS-106 -> DD-118. Source: user request, 2026-10-13.

### SF-98 The next step is always shown
The Agent Room status banner always says what to do next and offers that action: review the changes when the run waits for approval (Approve stays unavailable until the latest evidence is reviewed), approve after review, apply or merge after approval, and return to the workspace to plan the next phase when the run is complete.
Trace: R-111 -> BG-66 -> SF-98 -> UC-101 -> FR-96 -> QAS-107 -> DD-119. Source: user request, 2026-10-13.

### SF-99 Plan review and run completion are organised by phase
A phased goal shows its phases in Review the plan: which phase is under review (phase n of m), which are completed, which comes next, and a Plan phase n action when the next phase is ready to load. When a run finishes, the Agent Room says which phase completed and which phase is next, and that it is planned from the workspace; a completed phase is recorded even if the goal folder moved after the run started.
Trace: R-112 -> BG-67 -> SF-99 -> UC-102 -> FR-97 -> QAS-108 -> DD-121. Source: user request, 2026-10-13.

### SF-100 A blocking verification finding fails integration verification
When a verification report changed in the run records a blocking issue (a Blocking/차단 section with items, or a positive blocking-issue count), integration verification fails like a failing test, naming the report and the task responsible for the files the issue names, so the coordinator does not accept a candidate its verifier rejected and Fix with feedback drafts the correction for that task.
Trace: R-113 -> BG-68 -> SF-100 -> UC-103 -> FR-98 -> QAS-109 -> DD-120. Source: user request, 2026-10-13.

### SF-101 The run's phase beside the workspace name
The Agent Room titlebar shows, beside the workspace name, the phase the run executes (phase n of m and its name) and what it covers (the phase description, or its task list when the phase file has no description); the full text is in its tooltip.
Trace: R-114 -> BG-69 -> SF-101 -> UC-104 -> FR-99 -> QAS-110 -> DD-122. Source: user request, 2026-10-13.

### SF-102 Readable Agent Room text and agent icons sized to their names
The Agent Room's text is at least 11 px and scaled up in proportion (body text 14 px instead of 12 px) for readability, workspace screen text is at least 11 px, and the agent icons in the task list are the height of the name beside them instead of a large tile.
Trace: R-115 -> BG-70 -> SF-102 -> UC-105 -> FR-100 -> QAS-111 -> DD-123. Source: user request, 2026-10-13.

### SF-103 Task cards in Review the plan fold to one line
In Review the plan each task is folded by default, showing only its number, name and a one-line description (the first line of its instructions that is not a label); an arrow unfolds it to show and edit every field.
Trace: R-116 -> BG-71 -> SF-103 -> UC-106 -> FR-101 -> QAS-112 -> DD-124. Source: user request, 2026-10-13.

### SF-104 Review the whole phased plan up front
The coordinator plans every phase of a goal when the plan is generated, so Review the plan briefs each phase (what it will do, from the coordinator's analysis) and lists each phase's planned tasks, with the coordinator's analysis of the whole goal available; the phase about to run is open and its tasks are edited below, completed phases are marked, and later phases can be unfolded to review their tasks before any of them runs.
Trace: R-117 -> BG-72 -> SF-104 -> UC-107 -> FR-102 -> QAS-113 -> DD-125. Source: user request, 2026-10-13.

### SF-105 A run survives closing or losing the desktop app
Closing the desktop app (or the app process ending) must not end a run: the run coordinator and its agent workers keep working and the app reattaches when reopened. Closing the window while a run is active asks: Keep running in the background (default), Stop the run and close, or Cancel.
Trace: R-118 -> BG-73 -> SF-105 -> UC-108 -> FR-103 -> QAS-114 -> DD-127. Source: user request, 2026-10-13.

### SF-106 Interrupted runs recover and resume automatically
When a run is recorded as running but its coordinator and workers are gone (app killed, crash, reboot), opening the workspace or the Agent Room recovers it automatically (verifying every recorded process is absent, as Recover does) and, with automatic resume on by default, resumes it: completed tasks are kept, the interrupted task continues in its own native session (or a new one if the session cannot resume) with a note that its previous attempt was interrupted and its owned files must be inspected. After two consecutive automatic resumes that are interrupted again, it stops and asks the operator.
Trace: R-119 -> BG-74 -> SF-106 -> UC-109 -> FR-104 -> QAS-115 -> DD-128. Source: user request, 2026-10-13.

### SF-107 Interruptions and silent workers are visible
The Agent Room shows when a run was interrupted and recovered (banner history and coordinator Activity), collapses a worker's consecutive thinking_tokens events into one line (Thinking… n updates, last at hh:mm) instead of empty Thinking tokens rows, and warns when a running task has produced no output for several minutes or its process is gone, suggesting Recover.
Use the Room footer for transient run status and compact the visible active replan header (#1163).
Trace: R-120 -> BG-75 -> SF-107 -> UC-110 -> FR-105 -> QAS-116 -> DD-129. Source: user request, 2026-10-13.

### SF-108 Reassign tasks that have not started while the run is working
While a run is working, the operator can change the agent (and model) of a task that has not started yet, for example to move work from a busy Claude account to Codex; the change applies before that task starts. Running and finished tasks still need the run to be idle.
Trace: R-121 -> BG-76 -> SF-108 -> UC-111 -> FR-106 -> QAS-117 -> DD-130. Source: user request, 2026-10-13.

### SF-109 Agents run with the highest permission by default
Agent workers run with the highest permission their CLI offers by default (Claude without permission prompts and with the operator's MCP servers such as Playwright, so it can open and inspect a browser UI; Codex without approvals or sandbox), while the planning and review coordinator stays read-only. The operator can lower a profile's permission.
Trace: R-122 -> BG-77 -> SF-109 -> UC-112 -> FR-107 -> QAS-118 -> DD-131. Source: user request, 2026-10-13.

### SF-110 The coordinator resolves verification failures
When every task of a run has completed but integration verification fails (a failing test command or a verification report that records a blocking issue), the run does not stop at Failed waiting for the operator: the coordinator reviews the evidence, revises the tasks whose files must change and the verifying task, and the run resumes. A finding the run cannot resolve (outside every task scope, or needing an environment the agents lack) is recorded by the verifying task as a deferred non-blocking follow-up with its reason and owner. After three repair rounds without passing, the run stays Failed with the reason, for the operator to revise or reassign. Resume on such a failed run starts this repair.
Trace: R-123 -> BG-78 -> SF-110 -> UC-113 -> FR-108 -> QAS-119 -> DD-132. Source: user request, 2026-10-13.

### SF-111 Direct ordinary-folder execution and external baseline history
Keep ordinary-project Git objects and indexes in app-managed external history. Bind every run to its selected source root and recorded baseline. Expose Accept, baseline-restoring Reject, and owned-file edit warnings.
**GitHub #1101.** Use matching source exclusions in the folder snapshot and the external Git worktree.
Trace: R-124 -> BG-79 -> SF-111 -> UC-114 -> FR-109 -> QAS-120 -> DD-133. Source: user workspace-path requirement and Claude review, 2026-10-13.

### SF-197 Deleting workspaces needs no replacement name
Deleting a workspace asks for no new workspace name. When the current workspace is deleted, the most recently used other workspace opens, so several workspaces can be deleted in a row; only when none is left does one empty workspace start.
Trace: R-209 -> BG-164 -> SF-197 -> UC-201 -> FR-203 -> QAS-208 -> DD-221. Source: user request, 2026-10-13.

### SF-198 One goal screen with a single six-step stepper
A single six-step stepper element is shared by the Workspace screen and the Agent Room; it replaces the three Workspace tabs and the five-stage Room strip.
Amendment #439 (2026-11-04): The existing bundled icon map and trusted inline renderer include a pinned MIT OpenCode SVG; both native documents and the simulator carry the same asset without a new dependency.
Use the same disclosure cue for Goal details and history, task instructions, plan rows, integration verification, and result evidence (#1165).
Trace: R-210 -> BG-165 -> SF-198 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. Source: user, approved design #387, 2026-11-04.

### SF-112 Bilingual release documentation
Expose both manuals from the README and include their linked actual screenshots in release documentation assets.
Trace: R-125 -> BG-80 -> SF-112 -> UC-115 -> FR-110 -> QAS-121 -> DD-134. Source: user release/manual requests, 2026-10-14.

### SF-113 The app updates itself from GitHub releases
Every 10 minutes the app checks the latest GitHub release in the background. When a newer version exists, an update icon, a downward arrow, appears left of Settings; the icon and the workspace menu item Check for updates open the same dialog with the installed and latest versions. Update and restart downloads the archive for this platform, verifies it against the release SHA256SUMS, replaces the installed executable (or macOS app bundle) and restarts the app. It is refused while any run or app job is active, because restarting ends their agents. The update repository defaults to the project's GitHub repository. Settings can change it to a GitHub `owner/name` or an HTTPS repository URL on any GitHub-compatible host, such as an in-house GitHub Enterprise server; release notes, the archive and `SHA256SUMS` come from that repository's latest release, and only the repository is configured, not the download path (#130).
Trace: R-126 -> BG-81 -> SF-113 -> UC-116 -> FR-111 -> QAS-122 -> DD-135. Source: user request, 2026-10-14.


### SF-114 Persistent availability coordinator
Persist account availability deadlines and coordinator instructions in the run store. Parse an explicit Claude reset timezone, reflect the local resume time and countdown, and resume due work once under run ownership. For usage restrictions, an available reviewed fallback is eligible immediately, even with a short or unknown reset (#925). Manual reservations and transient-capacity retries retain their own deadlines. Reassignment removes the task reservation; Stop cancels automatic continuation; completed work never restarts. App exit does not own the watcher; reopening restores a missing watcher with an exclusive lease. Unknown zones, incomplete reset windows and profile/model changes never invent a deadline.
Apply a coordinator profile’s existing fallback policy to each invocation and record the acting profile and reason without changing the saved coordinator. (GitHub #1137)
Trace: R-127 → BG-82 → SF-114 → UC-117 → FR-112 → QAS-123 → DD-136. Source: user, 2026-10-14.

### SF-115 Theme tokens and theme preference

All interface colors come from semantic tokens (surface, ink, line, accent, ok, warn, err, info, titlebar); `data-theme` on the page root selects the light or dark set; the preference is stored with the language. Trace: R-128 / BG-83.

### SF-116 Plans know whether the project uses Git, and verification commands that cannot work are replaced
The planning coordinator is told whether the project folder is a Git repository and does not plan git test commands when it is not. If a planned test command cannot work in the project (for example git in a folder without Git) or an agent reports that its test command must change, the coordinator review replaces it with a command that verifies the same work instead of deferring the failure, and the replacement is recorded. Test commands of a folder without Git run against the history AgentConductor keeps outside it.
Trace: R-129 -> BG-84 -> SF-116 -> UC-119 -> FR-114 -> QAS-125 -> DD-138. Source: user request, 2026-10-14.

### SF-117 Compact capacity and consistent step introductions

Shared quota formatting preserves reset information in the accessible tooltip. Workspace cards use compact controls; three persistent step panels share a title/introduction hierarchy.
Trace: R-130 -> BG-85 -> SF-117 -> UC-120 -> FR-115 -> QAS-126 -> DD-139. Source: user, 2026-10-14.

### SF-118 Focused Settings and menu-based tool guide

Settings fields use explicit label/control spacing. Signal transport controls server-field visibility; the workspace menu opens the existing static installation guide.
Trace: R-131 -> BG-86 -> SF-118 -> UC-121 -> FR-116 -> QAS-127 -> DD-140. Source: user, 2026-10-14.

### SF-119 Custom CLIs that approve their own tools can run
A custom agent CLI that approves its own tool use (for example one set to auto-approve tools) can be marked so in its agent settings; it then runs after plan approval instead of being refused as unverified. The mark is the operator's claim for this machine and is not trusted when settings are imported from another machine.
Trace: R-132 -> BG-87 -> SF-119 -> UC-122 -> FR-117 -> QAS-128 -> DD-141. Source: user request, 2026-10-14.

### SF-120 Embedded release body

Expose the fetched GitHub body through update status and display it as bounded-height scrollable text below the release link.
Trace: R-133 -> BG-88 -> SF-120 -> UC-123 -> FR-118 -> QAS-129 -> DD-142. Source: user, 2026-10-14; next release after v0.1.18.

### SF-121 Server-linked automatic document tool selection

MCP document preview uses the registered workspace coordinator to select the appropriate discovered read tool and schema-valid arguments from enabled server configurations. Server selection, saved configuration and tool results stay linked; changing selection or configuration never displays another server’s stale catalogue. Manual per-tool source bindings are not required in the normal UI. Without a registered/configured coordinator, show registration guidance before launching any document selection. Large Jira/Confluence documents are first preserved as immutable local Markdown with complete source metadata and original hash; the coordinator derives bounded summaries for goal planning while the original remains inspectable. Write/destructive tools, unknown servers/tools and unrelated references are rejected. Follow docs/design-guide.md semantic colors, system fonts, wrapping, and Korean light/dark checks.
Trace: R-134 → BG-89 → SF-121 → UC-124 → FR-119 → QAS-130 → DD-143. Source: user, 2026-10-14.


### SF-122 Current planning job and CLI icon activity

Retrying plan generation clears the previous visible failure immediately, switches to Review, and shows the selected coordinator CLI icon pulsing with the existing agent-pulse opacity animation. No quota/status color is added. New job IDs control progress, completion and failure; retained logs remain available. CLI cards do not display the paid-fallback shortcut/tag; fallback stays configurable in Edit. Trace: R-135 → BG-90 → SF-122 → UC-125 → FR-120 → QAS-131 → DD-144. Source: user, 2026-10-14.


### SF-123 Actual review changes and structured API restrictions

Plans reverted to their saved values can be approved; actual workspace/plan edits and active jobs still block approval with localized reasons. Compare normalized editable task values against a saved snapshot, retaining null/default semantics and preserving the baseline across local task add/remove. Claude api_error usage_limit_reached / HTTP 429 is an Error even without type/is_error. Persist a quota restriction without inventing utilization or a reset from duration fields; explicit retry/reset timestamps bind the durable reservation and reviewed immediate quota fallback. Show the usage-limit reason instead of an opaque telemetry JSON blob. Trace: R-136 → BG-91 → SF-123 → UC-126 → FR-121 → QAS-132 → DD-145. Source: user, 2026-10-14.


### SF-124 / SF-125 Transport warnings and embedded manual

Codex reconnect attempts with a valid n/m counter and explicit WebSocket-to-HTTP fallback announcements are visible Warning events. All raw evidence/session IDs remain; turn.failed, real authentication/quota errors, missing final output, nonzero exit and timeout remain failures. No global Codex config is silently rewritten. The shared workspace menu opens bundled English/Korean user manuals offline with headings, lists, code blocks and safe text nodes; language switches update an open manual. The guide uses model_providers.openai-https (plural) and supports_websockets=false in user-level config. Follow managed Enterprise policy.
Trace: R-137 → BG-92 → SF-124 → UC-127 → FR-122 → QAS-133 → DD-146; R-138 → BG-93 → SF-125 → UC-128 → FR-123 → QAS-134 → DD-147. User, 2026-10-14.
Official setting reference: https://learn.chatgpt.com/docs/config-file/config-reference

### SF-126 Workspace and Agent Room feedback refinements
Step 1 shows the planning coordinator right of the workspace name and the project folder above the goal, without a divider. MCP lookups show that they are running; Preview opens its window at once with a progress pulse and fills it when the lookup ends or shows the failure. jira:KEY and confluence:ID references in the goal are shown as tags that stay plain, deletable text, and hovering one shows its title and summary. The goal heading status follows the started run instead of staying Started. In the Agent Room, account usage shows Enterprise budgets as a remaining percentage like the agent cards, and the task shown on the right has a strong border in the list.
Trace: R-139 -> BG-94 -> SF-126 -> UC-129 -> FR-124 -> QAS-135 -> DD-148. Source: user requests, 2026-10-14.

### SF-127 Runs keep going and stay visible
A model reply such as "Selected model is at capacity" is retried after a short wait, at most three times, for tasks and for the coordinator. Files an agent creates outside its owned paths in a project without its own Git (for example a CLI saving .custom-cli/plans) are moved out of the project into the run folder and recorded. Agent Room task rows lead with the reviewed task summary. A pressed button shows that its work is running, distinct from a disabled button, until the request and any background job it started end. The workspace page and the Agent Room stay open side by side: the operator switches freely, the room keeps its live progress, and the workspace shows the run state on its back-to-run button.
Trace: R-140 -> BG-95 -> SF-127 -> UC-130 -> FR-125 -> QAS-136 -> DD-149. Source: user requests, 2026-10-14.


### SF-128 / SF-129 Backend-aware prompts; direct Windows Common Item Dialog

The planner receives the workspace-selected coordination backend after operator rules, and every worker receives it after its task/dependency/lesson context. Local Rust requires no agentmemory daemon or CLI/MCP tool; progress remains normal owned CLI output captured by Rust. Agentmemory preferred delivery is host-owned and retains local fallback. Optional tool installation guidance cannot require or select a transport. Only registered checkpoint_v1 workers get addressed polling/ack/report instructions and exact executable-path shell examples; no new profile capability, peer recipient or approval is fabricated.

Windows folder/document/executable pickers call IFileOpenDialog directly on the IPC worker STA with the current owner, existing localization and file filters. FOS_PICKFOLDERS selects folders; filesystem/existing-path flags preserve validation. Cancellation returns None and UTF-16 paths retain Hangul, spaces and supplementary characters before common path normalization. No per-click PowerShell process, Forms load or dynamic C# compilation. Selection only fills the field; saving still validates it. macOS picker and deterministic fixture overrides are retained. Actual UI responsiveness must be checked on the target PC; no universal latency bound is claimed.

Trace: R-141 → BG-96 → SF-128 → UC-131 → FR-126 → QAS-137 → DD-150; R-142 → BG-97 → SF-129 → UC-132 → FR-127 → QAS-138 → DD-151. User, 2026-10-14.
Source: https://learn.microsoft.com/en-us/windows/win32/shell/common-file-dialog


### SF-130 Workspace transfer menu

Use the adjacent localized menu actions Export workspace and Import workspace. The operation remains the existing reviewed workspace configuration/goal archive transfer with local secrets and verification claims handled as before; no raw execution history or extra permission is added by the label change. Native request routing was separated into ui/dispatch.rs without changing dispatch semantics; the then-current 500-line bound is superseded by R-35.
Trace: R-143 → BG-98 → SF-130 → UC-133 → FR-128 → QAS-139 → DD-152. User, 2026-10-14.

### SF-131 Generated offline HTML manual

Markdown remains the editable source. A dependency-free converter produces standalone HTML for both languages; the native app loads the chosen language only when help opens.
Trace: R-144 -> BG-99 -> SF-131 -> UC-134 -> FR-129 -> QAS-140 -> DD-153. Source: user, 2026-10-14.


### SF-132 Saved-project Claude quota retry

Saving a project folder after an empty-folder Claude usage attempt immediately schedules a fresh query. Empty project paths are excluded from automatic Claude queries; other providers retain their account refresh schedule. Folder changes invalidate only Claude scheduling context, never grant trust or execution permissions.
Trace: R-145 → BG-100 → SF-132 → UC-135 → FR-130 → QAS-141 → DD-154. User, 2026-10-14.

### SF-133 Schema-constrained planning replies

Planning requests specify an explicit JSON Schema: phases, tasks, owned paths, dependencies and command arguments remain arrays, with registered agent IDs, required fields and no unknown properties. Claude receives --json-schema; Codex receives --output-schema bound to a retained local schema file. Other CLIs receive the exact schema in the planning prompt. Strict phase/task, ownership, role, dependency and human-approval validation remains unchanged; invalid objects are not guessed or silently reordered.
Trace: R-146 → BG-101 → SF-133 → UC-136 → FR-131 → QAS-142 → DD-155. User, 2026-10-14.

### SF-134 Activity-aware workspace navigation

Use the retained controller activity and report state instead of controller existence to guard navigation.
Trace: R-147 → BG-102 → SF-134 → UC-137 → FR-132 → QAS-143 → DD-156. GitHub #4, user2026-10-14.

### SF-135 Shared Claude prompt readiness

One readiness predicate is used by Unix PTY and Windows ConPTY; require the Claude banner and an input prompt, not an arbitrary cost currency character.
Trace: R-148 → BG-103 → SF-135 → UC-138 → FR-133 → QAS-144 → DD-157. GitHub #5, user2026-10-14.


### SF-136 Active workspace navigation

Create, open and switch workspaces while planning, metadata collection or execution is active. Keep the owned Startup, child handles, controller and window/run leases for each active workspace; restore that session when revisited and read its current report/logs. Settings and job descriptors already persist in startup.json; progress/evidence remains in the original run, so navigation neither stops workers nor overwrites CLI state. Idle sessions release their leases and reopen from disk as before. Serialize composite navigation, acquire the target first, and retain the original on target/registry failure. Completed parked sessions can release their leases for exact-name-confirmed deletion; active or unknown work remains protected. Ignore late workspace/closed-room responses, reset per-workspace refresh tracking, and request a fresh snapshot before editing the new view. Export/import continues to transfer the existing reviewed configuration archive; live process handles are not exported.
Trace: R-149 → BG-104 → SF-136 → UC-139 → FR-134 → QAS-145 → DD-158. User, 2026-10-15; supersedes the active-navigation restriction in DD-156.

### SF-137 New/select goal and project ownership

Expose existing goal cards with New goal and selection actions. Retain goal-local last-run links; clear current proposal and source preview on context change. Serialize new project binding through a small local lease.
Trace: R-150 → BG-105 → SF-137 → UC-140 → FR-135 → QAS-146 → DD-159. GitHub #6, user2026-10-15.

### SF-138 Rust-only application and build path
The application UI and runtime behavior, release packaging/manual generation, and project-owned verification executables are Rust programs. No JavaScript or Python interpreter is a distributed runtime requirement. Third-party source is not copied into the application; external authenticated agent CLIs remain user-installed integrations.
Trace: R-151 → BG-106 → SF-138 → UC-141 → FR-136 → QAS-147 → DD-160.

### SF-139 Bounded planning startup and recoverable status
Use the plan-operation timeout for save, baseline validation, and automatic snapshots while plan startup is active. Keep progress polling active after a request timeout and provide truthful recovery guidance.
Trace: R-152 → BG-107 → SF-139 → UC-142 → FR-137 → QAS-148 → DD-162. GitHub #36, 2026-10-19.

### SF-142 Local company build label
Embed an optional validated suffix from the empty-by-default repository file `company-suffix.txt` in the displayed version. Keep Cargo and update comparisons numeric; reject release packaging when the suffix is non-empty.
Trace: R-155 → BG-110 → SF-142 → UC-145 → FR-140/NFR-52 → QAS-151 → DD-165. GitHub #13.

### SF-141 Declarative custom CLI event and quota profiles
Store custom event names, session-ID JSON Pointer, quota argv, timeout, and normalized quota output pointer on each AgentProfile. Existing provider adapters remain the default for Claude, Codex, and OpenCode; custom profiles can opt into these fields without adding provider-specific Rust branches.
Trace: R-154 → BG-109 → SF-141 → UC-144 → FR-139 → QAS-150 → DDR-17 → DD-164. GitHub #12, 2026-10-19.

### SF-140 Retain timeout evidence, retry safely, and report blocked causes
On subprocess wall-timeout, persist attempt artifacts and audit evidence, keep the task pending during a bounded retry delay, and retry automatically unless a stop request exists. Surface the timeout in the run error banner; when retry is exhausted or the task ends blocked, place its cause in the final report.
Trace: R-153 → BG-108 → SF-140 → UC-143 → FR-138 → QAS-149 → DD-163. GitHub #44, 2026-10-19.

### SF-143 Expose finalization progress as a first-class workflow stage
Display a separate merge stage after verification and before workspace return. While applying an approved candidate, keep status, explanation and busy action visible in the main run banner; only completed runs reach the workspace stage.
Trace: R-156 → BG-111 → SF-143 → UC-146 → FR-141 → QAS-152 → DD-166.

### SF-144 Bound SQLite busy waits for concurrent task state
Configure a shared, finite SQLite busy timeout for writable and read-only run connections so transient cross-process locks can clear while persistent contention still returns an error.
Trace: R-157 → BG-112 → SF-144 → UC-147 → FR-142 → QAS-153 → DDR-18 → DD-167. GitHub #56.

### SF-145 Declarative custom CLI catalogs, arguments, and result contracts
Store a manual model catalog and optional argv-based discovery mapping in each custom profile. Describe model, session, reasoning, and other argument groups declaratively, including defaults, allowed values, and model-specific restrictions; allow validated task overrides and omit unresolved optional groups. Apply configured JSON Pointer extraction and pointer/value error conditions before normalizing result events. Preserve the configuration through profile editing and workspace import/export while leaving built-in adapters unchanged.
Trace: R-158 → BG-113 → SF-145 → UC-148 → FR-143/NFR-53 → QAS-154 → DDR-19 → DD-168. GitHub #62.

### SF-146 Provider-neutral live activity summary per running task
Derive, per running task, the last observed output time and kind, the current tool with its start time, and the owned-process state from data the run already records; refresh the elapsed times in the page every second without extra backend work.
Trace: R-159 → BG-114 → SF-146 → UC-149 → FR-144/NFR-54 → QAS-155 → DDR-20 → DD-169. GitHub #100, user, 2026-10-21.

### SF-148 Read-only coordinator chat as a bounded worker job

**GitHub #1099.** Reuse the offline Markdown viewer for display-only Room narratives and provide a preview next to the editable task prompt.

**GitHub #1088.** Present coordinator replies through the local Markdown viewer using the same rendering for live replies and restored conversations.

Run each question as a worker job of the existing job slot: the coordinator profile runs in the project folder with its read-only tools, receives the recent conversation and the manual, and returns one JSON answer that the page shows when the job completes.
Trace: R-161 → BG-116 → SF-148 → UC-151 → FR-146/NFR-55 → QAS-157 → DDR-22 → DD-171. GitHub #115, user, 2026-10-21.

### SF-147 Follow the run with the selected session
On each snapshot, compare the previous and current session states; when the selected session stopped running, select the next running session, or the integration entry while the run awaits a decision.
Trace: R-160 → BG-115 → SF-147 → UC-150 → FR-145 → QAS-156 → DDR-21 → DD-170. GitHub #109, user, 2026-10-21.

### SF-149 Reviewed scope recovery with restore preview
Report the failure (offending files, tasks' paths, quarantine), preview a scope change with the files it would restore and any conflicts, and apply it only against the preview's digest; applying revokes integration approval and leaves the run stopped so the existing Resume reuses finished work.
Trace: R-162 → BG-117 → SF-149 → UC-152 → FR-147/NFR-56 → QAS-158 → DDR-23 → DD-172. GitHub #122, user, 2026-10-22.

### SF-150 Coordinator triage of failed tasks inside the bounded repair loop
Extend the existing coordinator repair (integration failures) to runs that failed because a task failed: the recorded coordinator reviews the frozen task, stdout and stderr evidence, revises the tasks that must change, and the run resumes. Out-of-scope failures, quota waits, approvals and stops are never triaged; three review rounds bound the loop and then a person decides.
Trace: R-163 → BG-118 → SF-150 → UC-153 → FR-148/NFR-57 → QAS-159 → DDR-24 → DD-173. GitHub #135, user, 2026-10-22.

### SF-151 Step lessons recorded from coordinator and recovery decisions
Record a bounded, de-duplicated lesson in the run store whenever a coordinator revision, a replaced test command or an approved scope change is applied; add the newest lessons to every task prompt as evidence; return them with the task detail for the Agent Room; and rely on the run's memory outbox, plus a best-effort delivery when the agentmemory transport is preferred, to reach agentmemory.
Trace: R-164 → BG-119 → SF-151 → UC-154 → FR-149/NFR-58 → QAS-160 → DDR-25 → DD-174. GitHub #138, user, 2026-10-22.

### SF-152 Foldable inspector with decision-driven opening
A toggle in the inspector heading folds the column; a pure state step combines the operator's preference with a decision key derived from the run state, so a new decision opens the column once and the end of a decision restores the preference; the folded strip carries a warning dot that blinks while a decision is open. The preference is kept in the browser's local storage with a safe fallback.
Trace: R-165 → BG-120 → SF-152 → UC-155 → FR-150/NFR-59 → QAS-161 → DDR-26 → DD-175. GitHub #146, user, 2026-10-22.

### SF-153 Charter, gates and typed amendments
Store the charter with the run, run the plan, launch and runtime gates with the same checks, classify each violation with a code and a remedy, and apply a validated amendment according to its authority tier with audit and undo.
Trace: R-166 → BG-121 → SF-153 → UC-156 → FR-151/NFR-60 → QAS-162 → DDR-27 → DD-176. GitHub #149, user, 2026-10-22.

### SF-154 Decision record
Build one list of coordinator judgments from the run's audit records, return it with the coordinator view and per task, and count it in the snapshot.
Room Activity separates coordinator reports and report history from timestamped judgments and provider events. (GitHub #1124)
Trace: R-167 → BG-122 → SF-154 → UC-157 → FR-152/NFR-61 → QAS-163 → DDR-28 → DD-177. GitHub #149, user, 2026-10-22.

### SF-155 Launch gate with typed violations
`workflow::guardrail::launch_gate` returns the number of checks and the violations; `run` refuses to start with a message that names each code, records a passed gate as a `launch_gate` audit record and lists it as a gate judgment.
Trace: R-168 → BG-121 → SF-155 → UC-158 → FR-153/NFR-62 → QAS-164 → DDR-27 → DD-178. GitHub #149, user, 2026-10-22.

### SF-156 Typed amendments with validator, budget and undo
Extend the coordinator's revision with `add_paths` and `add_dependencies`; `guardrail::amend` validates and classifies; `workflow::amendments` applies low-risk amendments inside the review step, counts the budget from audit records, records applied, escalated and undone amendments, and undoes an applied one by restoring the recorded previous values.
Trace: R-169 → BG-121 → SF-156 → UC-159 → FR-154/NFR-63 → QAS-165 → DDR-29 → DD-179. GitHub #149, user, 2026-10-22.

### SF-157 Charter record, drift measure and goal-drift stop
Record the charter after the launch gate, include it in the review evidence, compute drift as the paths a task owns now that its charter entry did not, check it in the amendment validator, show it in the applied amendment, and re-record the charter when an operator approves a scope change.
Trace: R-170 → BG-121 → SF-157 → UC-160 → FR-155/NFR-64 → QAS-166 → DDR-30 → DD-180. GitHub #149, user, 2026-10-22.

### SF-158 Condition-based asynchronous test coordination
Coordinate integration tests through fixture markers and recorded workflow/process state, with bounded readiness deadlines and diagnostics. Keep test fixture files and support helpers below 300 lines; use a deterministic Rust process-tree fixture where shell startup timing is irrelevant to the behavior under test.
Trace: R-171 → BG-123 → SF-158 → UC-161 → FR-156/NFR-65 → QAS-167 → DDR-31 → DD-181. GitHub #156, 2026-10-22.

### SF-159 Coordinator request as a review round with an operator note
`workflow::coordinator_request` records the request, waits for the run lock, runs the run's recorded coordinator through the existing evidence review with the operator's text added, applies its typed result, resumes the run only when it revised tasks, and records completed or failed. The Agent Room sends it from the coordinator view as a broker action.
Trace: R-172 → BG-124 → SF-159 → UC-162 → FR-157/NFR-66 → QAS-168 → DDR-32 → DD-182. GitHub #165, user, 2026-10-23.

### SF-162 Rust review policy document
`docs/13-rust-review-policy.md` lists the adopted review rules, the explicit exclusions, the measured baseline and the checks that stay authoritative. It adds no executable gate; a candidate lint is added only after its violations are removed in a separate issue.
Trace: R-174 → BG-129 → SF-162 → UC-165 → FR-160/NFR-70/C-06 → QAS-171 → DDR-34 → DD-185. GitHub #169, user, 2026-10-23.

### SF-163 Documented unsafe sites and an undocumented-unsafe gate
Safety comments on every unsafe site in the library and binaries, and one CI step on macOS and Windows that denies `clippy::undocumented_unsafe_blocks` for those targets. Test targets are excluded: the `env::set_var` calls in tests are not made sound by a local invariant, because the test runner reads the environment from other threads.
Trace: R-175 → BG-130 → SF-163 → UC-166 → FR-161/NFR-71 → QAS-172 → DDR-35 → DD-186. GitHub #172, user, 2026-10-24.

### SF-164 Serialized environment helper and a gate over test targets
A test-support module that holds a process-wide lock for the whole test, applies variable changes through the only `unsafe` site and restores every original on drop, and a CI gate that now includes `--tests`.
Trace: R-176 → BG-131 → SF-164 → UC-167 → FR-162/NFR-72 → QAS-173 → DDR-36 → DD-187. GitHub #176, user, 2026-10-24.

### SF-165 Optimize prompt on the goal field
A bundled copy of the skill (SKILL.md and four reference files with the Apache-2.0 license text and a source note), a bounded coordinator job that applies its rewrite guidance to the supplied goal and answers, and a dialog that shows the proposed goal, the list of changes and open questions with **Use this goal** and **Keep mine**.
Trace: R-177 → BG-132 → SF-165 → UC-168 → FR-163/FR-164/NFR-73 → QAS-174/QAS-175 → DDR-37 → DD-188. GitHub #180, user, 2026-10-27.

### SF-166 Settings help buttons
Settings shows two buttons beside MCP servers and Clear cache that open the existing static guide and the offline manual.
Trace: R-178 → BG-133 → SF-166 → UC-169 → FR-165 → QAS-176 → DD-189. GitHub #184, user, 2026-10-27.

### SF-167 Persistent terminal-style chat
The server stores the conversation of the latest chat; the panel restores it, renders code blocks monospaced and offers New conversation, Enter to send, Shift+Enter for a line break and Up/Down to recall earlier questions.
Trace: R-179 → BG-134 → SF-167 → UC-170 → FR-166/FR-167 → QAS-177 → DD-190. GitHub #185, user, 2026-10-27.

### SF-168 Static labels removed
The title bar label, the sidebar note and the footer default-mode text are removed from the workspace and Agent Room pages with their styles and message keys.
Trace: R-180 → BG-135 → SF-168 → UC-171 → FR-168 → QAS-178 → DD-191. GitHub #190, user, 2026-10-27.

### SF-169 Resync after a failed send
After a rejected or timed-out send the panel reloads the stored conversation, then either keeps the accepted question and follows the job, or restores the typed text with the error.
Trace: R-181 → BG-136 → SF-169 → UC-172 → FR-169 → QAS-179 → DD-192. GitHub #197, user, 2026-10-28.

### SF-170 Request diagnostics log and guide
Every `chat` request and every request of one second or more is appended to a bounded `request-diagnostics.log`; the timeout notice shows the request kind; the manuals carry a decision table.
Trace: R-182 → BG-137 → SF-170 → UC-173 → FR-170 → QAS-180 → DD-193. GitHub #200, user, 2026-10-28.

### SF-171 CLI I/O protocol (acio)
Versioned JSON Schemas for the input document, the stdout event stream and the capability descriptor, with valid and invalid examples, exit-code rules, task types with per-model resolution, and a staged adoption path (declarative profile, wrapper, native). Design only in this step.
Trace: R-183 → BG-138 → SF-171 → UC-174 → FR-171/FR-172/FR-173/NFR-74 → QAS-181 → DDR-38 → DD-194/DD-195. GitHub #205, user, 2026-10-28.

### SF-172 Quiet background snapshots and active-time deadlines
Automatic workspace and room polls are marked as background work, so timeout errors update connectivity state without raising a toast. Shared page request deadlines pause while the page is hidden and restart after a stale callback or visibility resume. Explicit refreshes retain visible error feedback.
Trace: R-184 → BG-139 → SF-172 → UC-175 → FR-176/NFR-75 → QAS-182 → DDR-39 → DD-196. GitHub #221, user, 2026-10-28.

### SF-173 Launch opens the last used workspace
The launch path chooses a workspace from the saved list (last used first) instead of always opening the default folder. With none, an unused placeholder opens, is hidden from every list, and the page asks for the first workspace name; creating it retires the placeholder.
Trace: R-185 → BG-140 → SF-173 → UC-176 → FR-177 → QAS-183 → DD-197. GitHub #226, user, 2026-10-28.

### SF-174 Standard prompt form and bounded format retry
One shared builder assembles Document, Task and Format; the reviewer and worker prompts use it. The coordinator JSON call retries once when the reply cannot be read as the requested JSON.
Trace: R-186 → BG-141 → SF-174 → UC-177 → FR-178 → QAS-184 → DD-198. GitHub #235, user, 2026-10-29.

### SF-176 Workspace section in the chat prompt
The chat worker builds a Workspace section from the saved settings and the latest run's report and diff and places it between the manual and the conversation.
Trace: R-188 → BG-143 → SF-176 → UC-179 → FR-180 → QAS-186 → DD-200. GitHub #243, user, 2026-10-29.

### SF-175 Pending state for a chat send whose outcome is unknown
The chat panel keeps an unconfirmed message as a pending turn, keeps the send button disabled, and reconciles with the stored conversation as soon as it can be read.
Trace: R-187 → BG-142 → SF-175 → UC-178 → FR-179 → QAS-185 → DD-199. GitHub #241, user, 2026-10-29.

### SF-177 Fence scan that tries every block
The reply reader tries each fenced block in turn and skips the ones that do not parse or lack the field.
Trace: R-189 → BG-144 → SF-177 → UC-180 → FR-181 → QAS-187 → DD-201. GitHub #247, user, 2026-10-29.

### SF-178 Plan contract and scope correction
The output schema requires a non-empty paths array and test command, the prompt says verification tasks own a path, validation errors name the task and the field, and an empty scope is corrected once like an unsafe one.
Trace: R-190 → BG-145 → SF-178 → UC-181 → FR-182 → QAS-188 → DD-202. GitHub #251, user, 2026-10-29.

### SF-179 Non-blocking state revision and snapshot
HEAD is read from the Git files without a process; a layout the files cannot answer is refreshed by a short background task and read from a cache; the snapshot is built outside the settings lock; the request diagnostics log names a lock wait or a step of 500 ms or more.
Trace: R-191 → BG-146 → SF-179 → UC-182 → FR-183 → QAS-189 → DD-203. GitHub #234, user, 2026-10-30.

### SF-180 Chat in its own job slot, with the running work in its prompt
The chat worker is started in its own slot and followed through `chat_job` in the snapshot; planning, starting and chat no longer exclude each other. The chat prompt has a bounded Running work section built from the saved job and the planner's process folder; a rejected send appears as an error turn in the conversation.
Trace: R-192 → BG-147 → SF-180 → UC-183 → FR-184 → QAS-190 → DD-204. GitHub #261, user, 2026-10-30.

### SF-181 Task summary layout
The task summary is a grid whose third line, the facts line, is placed explicitly under the text column.
Trace: R-193 → BG-148 → SF-181 → UC-184 → FR-185 → QAS-191 → DD-205. GitHub #262, user, 2026-10-30.

### SF-182 Status board in the coordinator Activity tab, without the workflow rows
The tab starts with a board built from the snapshot the page already has, followed by the history without its `workflow` entries.
Trace: R-194 → BG-149 → SF-182 → UC-185 → FR-186 → QAS-192 → DD-206. GitHub #267, user, 2026-10-30.

### SF-183 End of the starting state
The page clears its "starting" mark when the run opens and when a start job ends.
Trace: R-195 → BG-150 → SF-183 → UC-186 → FR-187 → QAS-193 → DD-207. GitHub #269, user, 2026-10-30.

### SF-184 Live progress on every step of the JS pages
The workspace page shows planning and starting progress on every tab, with elapsed time counted from recorded start times, a lasting failure box for a failed start, optimize and model discovery in progress, and the age of the last snapshot when the app is slow to answer. The run screen shows why a task is pending, the silence of each running task, the integration verification in progress, a stop in progress, a run whose process is gone, the elapsed time of its own actions and the age of the last snapshot. The snapshot gives the run's process presence, the stop request, the verification step and the start time of UI actions.
Trace: R-196 → BG-151 → SF-184 → UC-187 → FR-188 → QAS-194 → DD-208. GitHub #273, user, 2026-10-31.

### SF-185 Version-checked manual header and recaptured screenshots
The manual header is checked against the package version; the six screenshots are captured from the current page in WKWebView over the live bridge's demo workspace.
Trace: R-197 → BG-152 → SF-185 → UC-188 → FR-189 → QAS-195 → DD-209. GitHub #277, user, 2026-10-31.

### SF-186 Elapsed time and staleness for chat, rewrite, MCP lookup and update
The chat working line, the goal rewrite status, the MCP review dialog, the tool discovery text, the source status line and the update dialog show the elapsed time of their job from its recorded start, redrawn every second, with the age of the last snapshot when it is over 5 s.
Trace: R-198 → BG-153 → SF-186 → UC-189 → FR-190 → QAS-196 → DD-210. GitHub #279, user, 2026-11-01.

### SF-187 One waiting sign for every request
Both pages send every request through one helper that marks the pressed button and names a request that has waited over 1 s with its time; refreshes are left out.
Trace: R-199 → BG-154 → SF-187 → UC-190 → FR-191 → QAS-197 → DD-211. GitHub #285, user, 2026-11-01.

### SF-188 Release doc checks
Tests for the version sentences and the screenshot references run on every change; a script compares the last interface change with the last capture or confirmation and gates publishing.
Trace: R-200 → BG-155 → SF-188 → UC-191 → FR-192 → QAS-198 → DD-212. GitHub #290, user, 2026-11-01.

### SF-189 Wait limit of the Claude usage query and its elapsed time
One shared limit of 60 s for starting the CLI, the trust screen, the prompt and the `/usage` answer; a timeout names that limit; the agent card counts the running query.
Trace: R-201 → BG-156 → SF-189 → UC-192 → FR-193 → QAS-199 → DD-213. GitHub #297, user, 2026-11-01.

### SF-190 Request kind guard
A node test extracts the request kinds from the page scripts and compares them with a classification in the test and with the quiet list of the waiting helper.
Trace: R-202 → BG-157 → SF-190 → UC-193 → FR-194 → QAS-200 → DD-214. GitHub #301, user, 2026-11-01.

### SF-200 Shared quota ring and popup data
Publish one native per-profile indicator with at most two selected ring rows and all provider window/budget rows. Trace: BG-167.

### SF-199 Ownership-checked Goal row actions
Provide read-only result/folder requests and a revision-bound, explicitly confirmed permanent deletion with nonblocking stop-and-retry. Trace: BG-166.

### SF-201 Exclusive Goal folder allocation and retained Workspace context
Allocate a new direct-child Goal directory exclusively, preserve existing IDs/paths across display edits and keep folder/coordinator/roles for a new Goal. Trace: BG-168.

### SF-202 Token ledger with Goal and Workspace totals
Keep an append-only ledger of reported input/output tokens per task attempt, derive per-Goal and per-Workspace totals from it, and show them in the task inspector (Session metrics), the Goal row, the result popup and the Workspace. Trace: BG-169.

SF-198 / #429 amendment (2026-11-04): Reuse the existing modal and revision-guarded planning path for Goal-specific coordinator/model confirmation. Preserve the five worker-role keys; the planning row remains informational and points to Workspace configuration.

### SF-203 About dialog with first-start display
A centered About dialog (description, credits, CLI install guide with copyable commands) shown once per app version and always available from the application menu. Trace: BG-170.

SF-198 / #865 amendment: agent registration has one visible entry point on the Agents rail rather than a duplicate application-menu group.

SF-198 / #866 amendment: the stepper is the sole Workspace settings navigation; the Workspace menu retains switching and file operations.

SF-198 / #867 amendment: left/right panels use the existing titlebar toggles without a second View menu.

### SF-204 Shared Help bug reporting and repository preference
A shared Help action opens a standard issue draft in the default browser. Its target follows the updater repository setting and changing that setting affects the next report. Trace: BG-171.

SF-198 / #878–#880 correction: task evidence remains readable, bounded and scrollable, and Goal-wide plan navigation resolves each selection in its own Phase.


SF-37 / #881: notification settings retain their draft and show an inline persistence error until a save succeeds; saving never sends a test message.

SF-121 / #882 correction: server discovery feeds coordinator-selected document reads rather than a second user-maintained mapping form.


SF-198 / SF-37 / SF-121 / #890: reference interactions cover historical task selection, readable log metadata, recoverable notification-save errors and MCP discovery status without manual bindings.

SF-121 / #898: visible, editable bracketed source tags and efficient bounded MCP document summarization; existing read-only permissions and source review remain enforced.

SF-121 / #918: a single reference entry point for both document sources beside a visible divider from prompt optimization.

SF-204 / #921: release notes for the running version are reachable from Help.


SF-114 / #925: share immediate quota fallback eligibility between scheduler and durable watcher; preserve original-account reset recovery when all fallback accounts are unavailable.


SF-198 / #927: show run diagnostics within the card and recovery actions in its footer; never create a separate run-status banner.
SF-178 / #928 / #929: planning rejects vacuous verification commands and asks for load-only checks on red-phase test tasks.

SF-109 / #931: share effective-mode/result-denial interpretation across CLI metadata verification and execution; retain mode evidence, diagnostic logs and partial files, and expose actionable configuration hints.


SF-165 amendment (#935, #936): provide a bounded clarification answer field and asynchronous re-optimization; replace proposal, changes and remaining questions only after a successful response.
SF-132 / #933 / #934: icon-only usage retry; automatic Claude usage query after a project folder is set.

#940: the production desktop has one supported WebView shell; the optional eframe UI and its launch/validation feature are removed.


#942: distinguish read-only coordinator result recovery from strict worker completion; preserve raw denial evidence and validate structured plans.


#944: One authoritative editable task list per reviewing Phase; completed and future Phases remain selectable read-only history.


#943: Outcome-grounded next-Phase planning, task change comparison, default-off automatic merge, durable audit and Stop-aware continuation.


#948: Truncate collapsed task metadata with ellipses and expose full translated tooltip values.


#954: Show the automatic-merge checkbox only for multi-Phase plans and persist only its flag, without a Workspace-saved announcement.


#955: Share change-based session refresh between Workspace and Room, coalescing in-flight requests.


#961: Resolve coordinator chat against current saved context while retaining input/profile validation and the single-chat slot.


#959: Rebind exact consent only at trusted automatic-fallback transitions, audit old/new plan digests, and surface failed merge jobs separately from human action jobs.


#958: Step 3 distinguishes pending next-Phase planning from ready review using the proposal target and running job.


#960: Scope Room tab state and loaded review evidence to run identity.


#957: Expandable Step 6 changed-file rows with per-file diff, line counts and stable background-refresh behavior.


#962: Session dialog mutation guard, pending feedback, safe focus restoration and destructive confirmation appearance.


#963: Selected-task and coordinator-review presentation are mutually exclusive.


#972 verification: existing Slack/webhook configuration, per-workspace enablement, local secrets and allowlisted inbound behavior were checked under R-43 / DD-79 / DD-81. See `docs/evidence/972-slack-verification.md`; no product behavior was added.


#997: Completed Goals are immutable while saved-stage views, read-only coordinator chat and New Goal remain available. Architecture trace and acceptance: [completed Goal contract](evidence/997-completed-goal.md).

## #1102 Reference-aware Goal history

Extend SF-137: reference-aware Goal folder names and a searchable, sortable, paginated Goal list within the current workspace.

### SF-205 Standard centered popup shell

Fixed title and actions surround a scrollable body. Close follows the same cancellation guard
as Escape. Trace: R-217 / BG-172.
