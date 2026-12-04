# Behavior contract

Authority: [approved design](README.md), 2026-11-04. English labels below describe the behavior;
the reference images intentionally retain the reviewed Korean UI.

## Workspace, Goal, and work products

A Workspace links a working directory and stores the coordinator and shared agent configuration.
It normally starts with one Goal and can contain more. Each Goal has its own description, role choices,
plan, phases, task state, audit trail, and result. Internal Goal folders use stable English identifiers.
Do not show "slug" as a workflow concept, invent phonetic transliterations, or rename existing folders
when display text changes. Backend folder metadata is authoritative.
Approved commit/merge results apply to the Workspace's linked working directory.
Git worktrees are optional; a non-worktree/non-Git workspace must not acquire a Git-only prerequisite.

## Titlebar and docked layout

Left-to-right order:

1. App icon, app name, version.
2. Divider exactly aligned with the left rail's right boundary.
3. Three-line menu icon, left rail toggle, Workspace name.
4. Flexible remaining space.
5. Downward update icon, existing coordinator-chat icon, existing settings gear, right inspector toggle.

The version is right-aligned immediately before the divider. Use the existing chat/gear artwork.
Toolbar buttons have transparent resting surfaces, a quiet hover fill, and a pointer cursor.
The menu opens below its actual button position, including after resizing.
Workspace name opens Workspace settings. Workspace sharing/export/import and agent installation help
remain menu actions; the mock's short menu is illustrative, not the complete menu inventory.

The left toggle hides/restores the whole rail and reallocates its space to the center.
The right toggle opens/closes a docked task inspector and reallocates center width.
The inspector starts **closed**, has no internal close button, no backdrop, no slide animation,
and never blocks interaction with the center or left rail. Both rails toggle independently.
Maximizing/fullscreen expands content space without scaling icons, type, or the 1.5px status border.
Its body scrolls independently. Main body, rails, and dialogs must not scroll one another.

## Left rail

Tabs appear as **Agents** then **Phases & tasks**. Steps 1–2 initially select Agents;
planning, execution, verification, and review initially select the task view.

Agent cards preserve Add, edit, model catalog/reload, delete, permissions, fallback/coordinator facts,
model count, drag reordering, and up/down ordering. The profile editor sets the agent's default model (from its queried list) and Effort (low to max, or the task type's level when empty); the models list names them first, and the task details change a task's Effort, where an empty choice returns to the agent default (GitHub #1024). The work and info tags flow as one wrapped group (no forced row break, no blank space), the Sessions tag shows only its count and lists running/waiting/failed/done counts with coloured dots on hover or focus (a click still opens session management), and they include a "Tasks N" tag when the current plan assigns tasks to the agent; hover or keyboard focus lists them as `T<n> <first prompt line>` (GitHub #1016). Agent removal uses the same red 18px trash
SVG as Goal removal, not the platform emoji. Executable paths remain editable in profile settings
but are not printed on cards. Do not show a fixed session-count capacity as current activity.

Agent/task status is shown by the avatar border: green for running/completed, yellow for waiting,
red for failure/attention. Only running avatars pulse. Hover/focus or activation exposes status text;
a small attention marker signals a decision/error. Do not insert a permanent status sentence in cards.
Reduced-motion mode removes pulses. Meaning is also available as text/accessibility labels.

Quota is a dual-ring icon beside the agent name. Each window has a muted, distinct color
shared with that window's label dot and meter in the clicked information popup. The windows come from provider data: do not assume
5-hour/week or manufacture an Enterprise allocation. Error/unsupported states must be distinguishable
from a real zero. Click opens actual values, window labels, reset time, observation time, and refresh;
errors show the real message and retry. Avatar status and quota activation are separate actions.
Quota updates stay asynchronous; default interval is five minutes, editable per agent.

The task rail shows the **current Phase and Task**, task completion count, and elapsed time.
Each row shows a small agent avatar, task number, task description, and ownership/dependency context.
The agent avatar carries status; do not replace the task description with a standalone agent name.
Task rows also retain compact Completed/Running/Waiting tags (and blocked/approval states),
so progress/dependency order is readable. Tags use green for running/completed, yellow for
waiting, and red for blocked/refused (displayed as 막힘 in the Korean reference). The existing dependency text still distinguishes parallel work.
A trailing chevron, quiet row separator, hover fill and selected accent edge make every task selectable.
Selecting a task updates the center and an already-open inspector without losing the chosen subview.

## Center and scrolling

The Goal header is compact. Step 1 shows Workspace settings while the Goal is being typed;
do not echo each keystroke as a second Goal title. Later steps use the saved Goal name. Their Goal list entry uses the same leading list icon, outlined button and
Goal-count badge as the Workspace Goal section, never a plain text link. All badges update together
when Goals are saved/deleted; an unsaved draft is not included.
The information row below is fixed-height, including when empty. Team briefing is an icon button immediately to the right of Goal list in the same action area,
including the Workspace Goal section. Its tooltip/accessibility name is Team briefing.
Completion counts and elapsed time belong to the left task rail, not a duplicate right header.

One stepper has six tabs, with neutral desktop-style tabs and a shared, subdued background for each
prepare/run/finish group. Prepare, Run, and Finish are visible icons inside three background groups
(1–3, 4–5, and 6), with no extra caption row above. Tooltips and the selected step description also
retain the group name. Avoid large pastel tab backgrounds. Selected tabs visually join their content. Tab labels remain single-line:
use ellipsis when constrained, with full text on hover; preserve complete accessible names.

During a run, the footer places current task activity and direct-write guidance immediately after the connection label. Each line truncates independently and reveals its full text on hover or keyboard focus. Dismissing guidance leaves task activity visible. Inactive messages clear individually.

While the next Phase is being planned, keep the Phase number, title, explanation and coordinator progress visible. Tighten the gaps around these labels and above the step tabs. Use compact heading and step-tab spacing through all six workflow stages.

Within every step card, keep the eyebrow/title/explanation header and action footer stationary.
Only the middle body scrolls. Long content must not push actions below the visible card.
Workspace and Goal are separate sections, each with breathing room above its heading.
Action explanations may wrap within the footer; do not silently cut a warning or required decision.

## Step flow

| Step | Body and transition |
|---|---|
| 1 Workspace | Name, working directory, coordinator, optional worktree; separate Goal section with description, import/optimize, Goal list and + New Goal; Save → 2 |
| 2 Agent roles | Goal-specific roles, agents, session models; prior roles are only a starting point; confirm → 3 |
| 3 Plan | Generate/progress/review, current Phase/Task, editable task scopes/dependencies/tests; approve → 4 |
| 4 Tasks | Selected task header; Activity, Changes and tests, Raw logs, Lessons; direction composer and context-appropriate actions |
| 5 Verify | Integration tests with outcomes/exit codes, coordinator judgments, failure feedback/rework; success → 6 |
| 6 Review and merge | Review changes (변경 검토), exact candidate, changed files, tests, human review/approve/reject/revise, then merge/accept |

During approval, the review footer keeps the primary action in place with the existing busy treatment. It shows Approving and a status message, disables all three actions, then restores Approve on failure or displays Accept changes on success.

Do not introduce steps 7–10 because the reference has ten scenarios. Scenario numbers are preview tooling.
A completed merge opens the result popup while preserving the step-6 context. If phases remain,
continue the same Goal through its next phase instead of treating a phase as a new Workspace.
New Goal starts at step 1 with the Workspace folder/coordinator preserved and prior roles available.

## Common anchored selection standard

All choice fields use the same anchored popup list: Workspace, coordinator/model, role assignment,
Fallback/model, task inspector, and Settings. Click the field itself; place the list immediately below
it (6px gap), or above if needed, keeping it inside the app frame. Do not open a separate assignment
modal or require an Edit → dialog → dropdown sequence. Current choice has a checkmark/tint.
Selecting a normal item updates the visible draft and dismisses the list immediately. The enclosing
Workspace/Goal save action persists the draft; choosing a value is not permission to change a live run.
Click outside/Escape dismisses without changing the value; Escape restores focus. Arrow keys move
through enabled options, Enter/Space select, and Tab dismisses to continue field navigation.
A nested choice list consumes Escape before its containing slide-over.

Step 1 offers coordinator Agent and Model side by side. Step 2 shows, per role:
**Role | Agent | Model → Fallback agent | Fallback model**. The muted 18px arrow separates primary
and alternate pairs. The UI display name is **Claude Code**; internal ID/CLI command stays `claude`.
Fallback must remain available, including self-hosted CLI choices. No fallback disables its model field.
Do not allow the primary agent as its own fallback; validate fallback cycles/availability in the backend.
Preserve the existing agent-profile fallback and model behavior when adding Goal-specific overrides.
Resolve an explicit role override before an inherited profile default; do not mutate unrelated roles.

Changing Agent rebuilds its supported model choices and resets the model to CLI default;
changing Fallback resets the fallback model. Never silently retain an incompatible model.
Catalog discovery remains asynchronous. Unsupported catalogs offer CLI default or explicit model-ID
input in the same popup; only that manual-entry branch needs an Apply button. Empty IDs are invalid.
A new Workspace coordinator seeds the planning role, subject to Goal-specific confirmation.
Catalog labels and models in the reference are fixtures, not a claim about current provider support.

## Task inspector contents

The right dock replaces the old task inspector without losing its capabilities:

| Section | Data/actions |
|---|---|
| Ownership and task | Owned paths, task/session IDs, instruction, dependencies, verification command |
| Assignment and model | Reassign to a registered agent, select/apply a supported session model, catalog availability |
| Availability | Actual restriction/reset information, manual resume schedule, countdown where available |
| Review candidate | Candidate revision, tests, exact evidence, approve/reject/merge gates |
| Tool requests | Pending commands/inputs and their existing human decision flow |
| Account usage | Selected account, provider windows, observation/source, refresh, honest unsupported/error state |
| Session metrics | Reported tokens, elapsed time, completed tasks, reported cost; never infer subscription cash |

Before a plan/task exists, show an empty-state explanation. Candidate actions stay disabled until
the relevant evidence/review conditions are met. Opening a panel must not approve, resume, or execute anything.
A running CLI without steering receives changes through the established checkpoint/memory protocol.

## Slide-overs and centered dialogs

Goal list, briefing, chat, and settings open from the right **over** the unchanged content.
Only one slide-over is active at a time. Confine it to the app frame; prevent animation/focus-induced
horizontal scrolling. On close, restore focus without scrolling the underlying app.
Backdrop/Escape/close controls apply to these slide-overs, not to the docked inspector.

The Goal list shows Goal name, state, current Phase/Task, and resume/result action.

GitHub #1152: clicking a Goal row anywhere outside its buttons, or pressing Enter/Space on the focused row, **inspects** that Goal. Inspecting is a different action from selecting or resuming it. The inspected row gets a 2px accent frame and a tinted background, and it expands to show the full goal text and each Phase with its state tag (Completed / In progress / Planned). Inspecting another row moves the highlight there. The active Goal, its settings and any running work stay unchanged; only the row's resume/select/result buttons switch Goals. The row's Expand/Collapse toggle is enabled only when there is something to expand (a goal text longer than two lines, or Phases). A one-line goal with no Phases shows the toggle disabled.
A folder icon beside that action opens the exact persisted Goal folder in Finder/Explorer.
The small red trash icon is at the far left of the same row, separated from the result/folder actions;
there is no dedicated deletion row. Its icon matches the folder glyph size. Compact spacing is required.

Trash first opens a centered confirmation naming the Goal and exact folder. Warn that the entire
folder and descendants are permanently deleted, without backup, recovery, or moving to Trash.
Cancel is the default. Cancel changes nothing. Actual deletion must stop/cancel owned jobs first,
finish cleanup, and delete only that Goal's verified folder; failure remains visible.
Never delete a Workspace root, unrelated folder, or follow a link outside the owned Goal root.
Deleting the last Goal leaves a usable empty list with + New Goal. The preview never deletes disk files.

The centered result popup immediately includes summary, changed files, tests, commit/target directory,
and lessons. Do not hide these behind "Result details" or add a "Start new goal…" shortcut here.
Both automatic completion and Goal-list Result use this same popup. Closing a result opened from
the list restores the unchanged list without another sliding animation.

Team briefing preserves snapshot/state/time, per-session current work, session/model/attempt,
process/observation, last activity, memory report/source/freshness, restrictions/attention, next action,
and approval summary. It is read-only and reflects recorded facts, not generated guesses.
Work, activity, memory summaries, attention, and next actions use the native Markdown viewer.
The capture labels remain plain text. The briefing body wraps prose and scrolls long code within
the block at 840 and 1280 pixels in both themes. Oversized input stays literal (#1118).
Chat and settings keep all existing functions even where the preview uses only sample controls. In the coordinator chat each turn names its speaker and time above a bubble: the coordinator on the left in a neutral bubble, the operator on the right in an accent bubble (GitHub #1020). Every Expand/Collapse toggle over folded text (task instruction, Goal list rows, plan tasks) sits above the text, so Collapse stays where Expand was and needs no scrolling (GitHub #1022).

## Statusbar and preview controls

Bottom left: connection/local-run status. Bottom right: actual worktree/folder identity and branch,
with small aligned folder/branch icons. Full path/name is available on hover. If worktrees or Git
are absent, report that state honestly; sample path/branch values are not backend defaults.
The update icon belongs in the titlebar, not this statusbar.

Preview arrows sit **below the app image**, in normal document flow. Their fixed-width label slot
keeps left/right arrow positions stable across all scenarios. They are not viewport-fixed overlays.
They are not application controls and must not be shipped.

## Profile editing and closing an active run (Claude review)

The agent-card Edit button opens the profile editor. The executable command/path remains visible
and editable there, with Browse, even though it is omitted from compact cards. Preserve provider,
agent ID, JSON argument arrays, read-only arguments, stdin/task-file input, concurrent sessions,
quota refresh interval, fallback agent/model and the existing CLI-permission explanation.
Apply validates and closes; Cancel changes nothing. This reference stores fixture edits only,
and Browse illustrates the host file picker without accessing or executing files.

R-118 is inherited from merged PR #383, not a new implementation in this design. When the actual
backend reports an active run on window close, show a centered confirmation with three choices:
Cancel, Stop the run and close, Keep running in the background. Keep running is the focused default.
Cancel leaves the window/run/drafts untouched; Keep closes only the window and preserves the run;
Stop requests the durable stop before closing. Reopening restores the recorded run.
The merged host's fallback for a second close within 10 seconds or an unresponsive page remains
backend behavior, not an extra mock feature. The menu's Close action opens this preview safely;
choosing an option never closes the browser or stops a real process in the reference.

## Plan approval presentation

GitHub #830: Plan approval proceeds directly from the reviewed plan into execution.
Do not display the legacy Exact plan approval evidence disclosure or reopen a separate
confirmation dialog. The start request still carries the exact reviewed plan digest;
backend validation of plan identity, permissions, and scope remains mandatory.

## Task removal hint

GitHub #833: expanded Plan tasks show a localized tooltip on Remove task:
"Only manually added tasks can be removed." The hint also applies when the
control is disabled and must update when the UI language changes.

## Plan introduction freshness

GitHub #831: when a Goal or Workspace has no current plan proposal, show the
instruction to generate a plan. Clear the previous Goal's task-count introduction
before planning begins; only describe proposed tasks once that proposal exists.

## Goal-wide Phase position

GitHub #832: the Plan heading and selected task summary use the current proposal's
Phase in the active Goal's full Phase list. Task position remains local to that
Phase. Single-Phase plans without Phase metadata retain Phase 1/1.

## Menu entry points (0.2.4)

The Workspace group retains recent/New/Open/Export/Import actions. Workspace settings are opened through step 1. There is no Agents or View group: use Add in the Agents rail and the titlebar panel toggles. Plan rules, Messenger, Settings, Help and Close remain available. These changes remove duplicate navigation only.

## Slide panels close from outside (#1038)

Every slide panel (coordinator chat, Settings, Goal list, team briefing) closes on a click outside it, without
saving. The coordinator chat also has a Close button at the bottom, beside Send.

Coordinator Markdown replies render inside the existing reply bubble. Wide tables and code scroll within the bubble.

## Tool check timeout (#1033)

Settings holds the tool check timeout in seconds (default 60, 5 to 600) with a one-line hint. It bounds
the Git status check that runs before an agent's tool call is allowed; when it runs out only that tool
call is denied and the denial points to this setting. It is saved with the other settings.

## Bug reports

Help → Report a bug opens a prefilled issue composer in the default browser. The
application target shares the updater repository preference, including Enterprise
HTTPS hosts. GitHub handles login and final submission; automatic context is limited
to version, OS and architecture. The preview demonstrates the same Help action.

#1027: before the browser opens, a dialog lists the logs that can be zipped: version and
OS (always included), request diagnostics, the messenger log and the latest run's error
output, each with its size; missing logs are unchecked and disabled. Zip and open report
writes the chosen logs to the Downloads folder as one zip, keeping only each log's last
256 KB with tokens, API keys and webhook URLs masked, reveals it in Finder or Explorer, and
opens the draft with a Logs section that says to drag that zip in. Report without logs opens
the plain draft; Cancel sends nothing.

## MCP registration and automatic tool selection (#882)

Normal MCP settings lists registered servers, discovery status and errors, and the add/edit form. It has no Jira/Confluence tool-binding selectors, argument form or duplicate text catalog. The workspace coordinator chooses tools and schema-valid arguments for Goal source preview; compatible legacy binding data remains internal and round-trippable through advanced JSON.


## 0.2.5 evidence states (#890)
The plan reference includes a completed earlier Phase whose task opens read-only details immediately; selecting it again keeps it open, while the current Phase restores the editable plan. Raw logs retain record metadata and message line breaks in bounded scrolling blocks. The messenger editor stays open while saving and retains its draft plus an in-flow error on persistence failure. MCP settings shows server rows and discovery status/count/errors, without a duplicate text catalog or manual bindings. Dedicated parity entries compare these evidence surfaces; content and navigation assertions accompany style checks. Screenshot filenames explicitly identify history, raw logs, saving and failure states.


## Workspace save and required-state feedback (#905 / #906)

Save persists edits and stays on Workspace; Save and go to step2 persists before navigation. Unapplied current Jira/Confluence references trigger a non-blocking reminder to preview, review and apply sources before planning. Empty required controls and invalid values use the theme error border and aria-invalid until corrected. A CLI default model remains valid when its agent is selected; keep visible focus styling.


## Source review disclosure and selection (#916 / #917)

The guide starts expanded and remains under operator control across progress, completion, retries and reopening. Card rendering never sets disclosure state. Source headers keep fixed16px checkbox controls, bounded reference/title ellipses with full tooltips and state/time inside the dialog. Checked required sources remain visibly checked while disabled; optional selections remain editable. Apply sends exactly checked references and retains required-Jira enforcement.


## Optimizer confirmation review (#935/#936)

The optimization result uses 13px secondary lists with 1.6 line height. Confirmation questions reveal one labeled multiline answer field and a Re-optimize with answers action. Empty input disables that action. A request uses the visible proposed goal and the confirmation/answer context, retaining the original workspace goal until Use this goal. While work runs, show existing elapsed/busy feedback and prevent duplicate requests; failed work retains the result and answers. A successful reply replaces the goal proposal, changes and remaining questions; no remaining questions hides the answer section.


## Completed Goal archive (#997)

Open `preview.html?goal=completed#7` for the completed-Goal scenario. All six stage tabs remain navigable. The fixed information line reads “Completed · Read-only” and links to New Goal without adding a new banner above the tabs.

- Goal text, coordinator/role/model/fallback choices, task assignment/model changes, scheduling, feedback, stop/recovery, plan regeneration, auto-merge and approval/merge actions are unavailable. Disabled controls explain that changes require a new Goal.
- Plan/task expansion, logs, diffs, test results, final results, history, quota refresh, briefing, folder links and coordinator questions remain available. The task inspector follows the same rule.
- Coordinator chat accepts questions and explains the new-Goal path for changes; it never changes the archived plan or results.
- On an empty suggestion-enabled field, Tab or Right Arrow inserts the visible suggestion without submitting it. Typing dismisses it until focus returns. Shift+Tab and Tab in a filled field retain normal keyboard navigation.
- Goal deletion retains its existing explicit permanent-deletion confirmation. New Goal restores editable inputs without modifying the completed Goal.
- This is an interactive reference fixture, not backend enforcement. Production must enforce the same rule on every mutating dispatch path, including coordinator review requests, while keeping chat/history/reset operational.
- Global account/workspace configuration is distinct from the archived Goal. The fixture conservatively disables the combined workspace-save actions while that Goal is selected; the new-Goal path remains available.

Completed-Goal stage tabs support direct click, Enter/Space, Left/Right and Home/End. Steps 1–3 expose the saved workspace/Goal configuration, role assignments and plan in read-only form; selecting a tab never restarts a stage.

## Goal history by reference (#1102)

The Goal List shows saved Jira keys and Confluence page IDs. Search by Goal text, folder
name, or reference. The list starts with the newest Goal creation date and offers oldest
first. Reference sorts use numeric order, with unreferenced Goals last. Pages contain up to ten Goals. The `preview.html#workspace` entry opens the list
with twelve sample Goals so both pages can be explored.

## Compact Room header and log rendering (#1105)

The Room opens with the Goal title, Goal List, Team Briefing, and run status on one
row. The step tabs follow immediately. Expand to reveal the full Goal and the
secondary run details. Collapse to reclaim that space without affecting selection.
Activity rows use less padding above their timestamps and messages. The Raw Logs
tab renders Markdown with hard line breaks and keeps structured records readable.

Goal token usage (GitHub #1169): each run Goal row in the Goal list has a "토큰" button
(bar-chart icon plus label, accessible name "<Goal> 토큰 사용량") beside the folder button; draft Goals have
none. The row's right column stacks the state (two lines), the main action (icon plus label), then the tools
row: tokens, folder, and the bordered delete button set apart by a divider. The task inspector keeps the
selected task's reported input/output tokens. The button opens a dialog with the Goal total (input, output,
total), a by-agent table (agent, task count, input, output, total) and a by-task table (T#, summary, agent,
input, output, total). A task's tokens are the sum of every usage report across its attempts; tasks that never
reported usage say "보고되지 않음" and are left out of the totals, and the note says how many tasks reported.
