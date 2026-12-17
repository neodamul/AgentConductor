# Release UI end-to-end test plan

Status: **draft for approval** (GitHub #1312). Decisions D1–D4 were answered by the user on
2026-12-16 and are reflected below (section 10). Nothing is implemented yet; implementation starts
only after the plan is approved.

## 1. Goal

Every release is currently checked by hand with this walkthrough:

1. Create a workspace, or open an existing one.
2. Add a goal.
3. Let the agents plan and run it (orchestration).
4. Add a second goal.
5. Exercise every feature from the UI.

This plan replaces the manual walkthrough with an automated scenario suite. The suite drives the
**real UI** against the **real backend** on macOS and Windows. It runs **on request** only, not in
the release PR CI (D3). When it runs before a release, a failed scenario blocks that tag.

Out of scope:

- Pixel comparison against the approved mock. `tests/design_parity` already covers this.
- Unit-level checks. The existing Rust and `tests/*.cjs` suites already cover these.

## 2. What exists today, and the gap

| Layer | What it covers | Gap |
| --- | --- | --- |
| `tests/ui_sim` and about 180 `tests/*.cjs` | The real HTML, CSS and JS in headless Chrome over CDP (`tests/design_parity/cdp.cjs`). The native bridge is **faked** with canned `SIM.reply` answers. | The backend never runs, so a broken request, state file or workflow step passes. |
| `src/release_smoke` (packaged workflow) | The packaged binary runs plan → run → review → diff with a fixture worker, through the CLI. | No UI is involved. |
| Rust integration tests | Workflow, coordinator, quota, merge and recovery logic. | No UI is involved. |
| Manual walkthrough | Everything, end to end. | Slow, not repeatable, and easy to skip. |

The missing piece is a test that clicks through the real UI while the real backend creates the
workspace, runs the agents, and stores and reloads state.

## 3. Approach

### 3.1 Main lane: real backend behind the real UI in headless Chrome

The UI talks to Rust through one bridge. The page calls `window.webkit.messageHandlers.agentconductor`
or `window.__acRequest`, and Rust answers in `Room::route(bytes) -> Value` (`src/ui/dispatch.rs`).
The plan reuses that seam:

- **Harness subcommand** `agentconductor ui-harness --root <temp> --port 0`. It is hidden and test
  only.
  - It builds the same `Room` and state that the native window uses.
  - It serves `Room::route` on `127.0.0.1` with a random per-run token.
  - It serves the same documents that the native window loads (`ui::document`, with
    `{{APP_VERSION}}` filled in).
  - It lives in the repository but is compiled only with a Cargo feature `e2e` (D1). Release builds
    never enable the feature, so the shipped binary does not contain it. A source test checks that
    the release workflow builds without `e2e`.
- **Runner** (`tests/e2e/run.cjs`, Node). It reuses `tests/design_parity/cdp.cjs`.
  - It launches headless Chrome and opens the harness URL.
  - It injects `window.__acRequest = packet => fetch(...)` before the page scripts run.
  - It drives the UI only through the DOM (click, type, choose), like a user would. It uses the
    `until` and `check` helpers the existing tests already use.
  - Scenarios never call the bridge directly. A scenario may *read* backend state through a
    harness-only `GET /state` endpoint to assert results.
- **Why not drive the native window?**
  - macOS WKWebView has no automation protocol.
  - WebView2 automation would cover Windows only.
  - The bridge seam covers both platforms with the same scenarios, and it runs headless.
  - Section 3.3 adds a small native-shell check.

### 3.2 Agents: deterministic fixture CLIs by default, a live lane on request

**Default: fixture agents.**

- Existing fixture CLIs such as `mock_agent`, `planning_schema_agent`, `fail_once_agent`,
  `claude_policy_agent` and `amend_agent` are built as test binaries.
- The scenario **adds them as custom agent profiles through the agent-card UI**, as a user adds
  any CLI.
- Each fixture follows a script chosen by an argument:
  - plan a fixed two-task or two-phase goal
  - write the owned files
  - request a tool (allow and deny paths)
  - fail once, then succeed
  - report quota exhaustion
  - produce an out-of-scope change
- Planning, workers, verification, review and merge run as real processes on a real temporary git
  repository. The runs are offline, free and repeatable.

**Optional live lane (`--live`).** It keeps usage as low as possible (D2).

- By default it uses **opencode with a free model** as both coordinator and worker. It needs no paid
  quota.
- `--live claude` or `--live codex` runs a paid CLI. Use it only when asked, and then only for the
  step that needs it.
- It runs one small goal (two tasks, one docs change and one test) on a throwaway repository, with
  a time limit, a task limit and a single attempt per task.
- It runs locally on request and never in CI, because CI has no credentials and must have none.
- It skips with a clear reason when opencode or the free model is not available.
- Its results are marked `live` in the report, together with the CLI and model used.

**Isolation.**

- Each run gets a temporary home, desktop root, settings and repository.
- It never touches the user's workspaces or the running app (`/Applications/AgentConductor.app`).
- It makes no network calls outside the live lane. The update check uses a local stub release
  feed.

### 3.3 Native shell check (small, per release)

The packaged app opens in an isolated home. The check confirms:

- the window opens, titled `AgentConductor` (the title carries no version since #772)
- the bundle's `Info.plist` names the release version (`0.3.N.M`, Cargo.toml plus hotfix.txt)
- the window opens at its saved frame (`NSWindow Frame AgentConductorMain`, backed up and restored)
- the real Quit leaves no process behind

`tests/e2e/native_shell.cjs <zip>` runs it on macOS against the packaged zip, reading the window list
with `CGWindowListCopyWindowInfo` (`tests/e2e/lib/macos_windows.js`). It refuses to start while any
AgentConductor runs (D9) and quits through the app's own command (D8), so the first run asks for
Automation permission; the window title needs Screen Recording permission for the terminal. It writes
`target/e2e-report/<version>-darwin/native-shell.json`. Nothing else needs the native window, because
the main lane covers behavior.

## 4. Steps and shortcuts

The normal flow is the reference (D4). It is split into named steps that run in order:

| Step | Covers |
| --- | --- |
| `agents` | S1/S2: the coordinator and worker fixture agents, added through the agent dialog |
| `workspace` | S1 (S1b in P2): name, repository from the picker, coordinator, first Goal |
| `goal1-plan` | S3: the coordinator drafts the plan |
| `goal1-run` | S4: approve and run; every task done |
| `goal1-review` | S5: approve, merge, finished result; `main` holds the change |
| `goal2` | S3/S6: edit the worker on its card, add a second Goal, run it to merge |
| `goal3-phases` | S6/S3: a two-Phase plan; automatic merge carries Phase 1 into a re-planned Phase 2 |
| `goal4-revise` | S5: feedback to one task from its view, the task runs again, then approve and merge |
| `settings` | S7: Korean and dark theme from Settings, and back |
| `update` | S7: the update dialog against a local release feed: up to date, then a newer release |
| later steps | S1b, S2, S7 rest, S8–S10 (P2) |

The agents come before the workspace form because the form's coordinator choice lists registered
agents. The steps live in `tests/e2e/steps.cjs`.

- **Checkpoint after each step.** When a step passes, the runner saves a checkpoint under
  `target/e2e-run/<name>/checkpoints/<step>/`: the temporary home, workspace and repository, plus the
  backend state.
- **Start from a step.** `node tests/e2e/run.cjs --from goal1-run` restores the checkpoint of the
  previous step and continues from there. After a stop to fix something, the run resumes at that
  point instead of starting over.
- **Run a range.** `--from goal1-run --to goal1-review` runs only those steps.
- **Missing checkpoint.** If no checkpoint exists, the runner builds the earlier steps quickly with
  fixture agents, then starts the requested step.
- **List the steps.** `--list` prints the steps and the checkpoints already saved.
- **Stale checkpoint.** A checkpoint records the commit it was made on. After a code change it is
  still used, and the report notes that the run resumed from an older commit. `--fresh` ignores
  saved checkpoints.

## 5. Scenario list

Each scenario starts from a known fixture state. Every scenario can run alone; `ALL` runs them in
order and reuses state where the flow does (S3 → S4 → S5 → S6).

| ID | Scenario | Main UI steps | Asserts |
| --- | --- | --- | --- |
| S1 | Create a workspace | New workspace → name → choose repository folder → coordinator → save | Workspace is listed and opens; the settings file exists; the stepper is on step 1 |
| S1b | Open an existing workspace | Start the harness with a prepared workspace → switch workspaces from the menu | Settings, agents and goal history load unchanged |
| S2 | Workspace and agent setup | Add, edit, reorder and delete agent cards (fixture CLIs); profile dialog; role assignment; MCP preview and apply; import settings; read-only completed-Goal guard | Profiles persist after reload; roles are validated; MCP JSON is saved |
| S3 | Goal 1: plan | Enter goal → optimize goal → prepare plan → plan review: read plan, edit, regenerate, auto-merge toggle | Planning job progress is shown; the plan has the fixture tasks; edits persist |
| S4 | Goal 1: orchestrate | Approve and run → Room: task rows, activity log, tool request (allow and deny), feedback, reassign, model and effort, stop and resume, schedule, quota wait and resume | Task states advance in the UI and in `/state`; the decision rows show the tool input (#1310) |
| S5 | Goal 1: verify, review and merge | Integration verification card → a failed check → recovery → review diff and evidence → revise or deny → approve → merge → result popup | Merge commit on the branch; Goal completed; read-only view (#997); status pill says Completed (#1248) |
| S6 | Goal 2 on the same workspace | New Goal → multi-phase plan → phase automation → completion | Goal 1 history stays read-only and viewable; Goal 2 completes; the Goal list shows both |
| S7 | Everything around the run | Coordinator chat, team briefing, Goal list slide-over, Settings (language en/ko, theme light/dark, activity details, timeouts), Help → manual, bug-report export, update dialog (stub feed: newer, rebuilt #1306, up to date) | Each panel opens, acts and closes; settings persist; the export zip exists |
| S8 | Failure paths | Agent CLI missing; fail once with fallback; out-of-scope change recovery; outdated coordinator report (#1305); planning interrupted and retried (#1245) | The documented recovery UI appears and works |
| S9 | Restart mid-run | Stop the harness during S4 and start it again → reopen the Room | The run resumes; no duplicate tasks; the activity log continues |
| S10 | Folder (non-git) workspace | S1 → S5 with a plain folder | Changes are applied to the folder; owned-change review works |

Language and theme matrix: S1, S3, S5 and S7 run in en/light and ko/dark. The other scenarios run in
en/light.

### 4.1 "Every feature" stays honest: the coverage inventory

`tests/e2e/coverage.json` lists every UI action the backend accepts: the packet `kind`s routed in
`src/ui/dispatch.rs` and the Room action kinds. Each action names the scenario step that covers it,
or an exemption with a reason, for example "platform picker, covered by native check".

The runner fails when the dispatcher accepts a kind that the inventory does not list. A new feature
therefore cannot ship without a scenario, or without an explicit decision to exempt it.

## 6. Implementation outline

| Piece | Location | Notes |
| --- | --- | --- |
| Harness subcommand | `src/ui/harness.rs` (feature `e2e`) | `Room` and `route` over local HTTP, a token check, `GET /state` and `POST /shutdown` |
| Runner and helpers | `tests/e2e/run.cjs`, `tests/e2e/lib/*.cjs` | Chrome over the existing CDP helper; step logging; screenshots |
| Scenarios | `tests/e2e/scenarios/S*.cjs` | One file per scenario; shared fixtures |
| Fixture agents | `tests/support/*` (existing) plus a `scripted_agent` mode list | No real network |
| Stub release feed | Served by the harness | Used by S7 update checks |
| Coverage inventory | `tests/e2e/coverage.json` plus a Rust test that compares it with the dispatcher | Fails on an uncovered kind |
| Step checkpoints | `tests/e2e/lib/checkpoint.cjs` | Save, restore and list per-step state; `--from`, `--to`, `--fresh` |
| Release-build guard | Rust source test | The release workflow builds without the `e2e` feature |

The 300-line limit for source and test files and the existing layout tests apply to every new file.

## 7. How to run it

Local (macOS or Windows). Needs Rust (`cargo`, `rustc`), Node.js, git and Google Chrome (or `CHROME` set to another
Chromium browser such as Edge); on another
machine `git pull` on `main` is enough, then:

```bash
cargo build --features e2e
node tests/e2e/run.cjs                       # every step, fixture agents
node tests/e2e/run.cjs --from goal1-run      # resume from the previous step's checkpoint
node tests/e2e/run.cjs --from goal1-run --to goal1-review
node tests/e2e/run.cjs --list                # steps and saved checkpoints
node tests/e2e/run.cjs --fresh               # forget saved checkpoints first
node tests/e2e/run.cjs --keep                # keep the temporary workspace for inspection
node tests/e2e/run.cjs --live                # live lane: OpenCode on a free model, Goal 1 only
node tests/e2e/run.cjs --live opencode/MODEL  # the same with another OpenCode model
node tests/e2e/native_shell.cjs agentconductor-aarch64-apple-darwin-*.zip  # macOS native shell, app quit first
```

A plain `cargo build` or `cargo test` replaces `target/debug/agentconductor` with a binary without
the harness, so the runner runs `cargo build --features e2e` first (a no-op when current). Set
`AC_E2E_BIN` to use another harness binary instead.

When it runs:

- Only on request (D3). The release PR CI keeps its current checks and does not run this suite.
- When asked before a release, Claude runs the fixture suite locally, and the live lane and the
  native-shell check if requested. A failure blocks that tag until it is fixed and the run resumes
  from the failed step.

Target time: about 15 minutes per OS for the fixture suite. The P1 steps take under a minute on macOS.

## 8. Reporting

Each run writes `target/e2e-report/<version>-<os>/`:

- `report.json`: for each scenario and step, the status, duration and failure message.
- `report.html`: a readable summary with a screenshot after each scenario and at every failure.
- `console.log`: page console errors (any error fails the step) and the harness log tail.
- On failure: the DOM snapshot, the backend `/state` and the temporary workspace path. With
  `--keep`, the workspace is kept.

The report stays local. After a run, Claude reports the result in chat: each step's pass or fail,
its duration, and the report path. When the run belongs to a release, Claude also posts the summary
to the release PR, with the live-lane result marked `live`.

## 9. Phases

| Phase | Content | Done when |
| --- | --- | --- |
| P1 | Harness, runner, fixture agent scripts; S1, S3, S4, S5 normal flow; step checkpoints and `--from`; report | Goal 1 runs end to end through the UI on both operating systems, and a run resumes from any step |
| P2 | S1b, S2, S6–S10; coverage inventory and its check | Every dispatcher kind is covered or exempted |
| P3 | Live lane with opencode free models; native-shell check | Used for one real release |

Status: P1 is implemented and passes on macOS. P2 covers 98 of the 104 UI action kinds with a step;
6 are exempt and none stay `planned` in `coverage.json`. The last four have their own steps:
`update-apply` discards the start-job record a crash leaves (D5), `native-callback` switches a
full-access Claude agent whose CLI ran in a weaker mode, `mcp-applied` reviews a completed Goal's
applied Jira source read-only, and `next-phase` plans Phase 2 from the result dialog with the Phase
chain paused (D6). Besides the P1 Goals the walkthrough now runs S1b (switching back to a workspace keeps its Goals,
and a hidden one reopens), S2 (MCP sources,
model discovery), S4 (Room tools, sessions, plan amendment undo, tool requests through a Claude policy
fixture), S5 to S7, S8 (usage limit with a scheduled resume, a coordinator request on a failed run),
S9 (a crash mid-run, then recovery) and S10 (a plain-folder workspace). The e2e environment holds an
offline `curl` (`tests/support/e2e_curl.rs`) that serves the release feed and refuses every other
request, a per-run temporary folder (session leases live there) and a marker folder for mocks that
fail only once. P3's live lane works: `--live` registers one OpenCode agent on
`opencode/deepseek-v4.1-flash-free` through the agent dialog as coordinator and worker and walks Goal 1
(a one-file Goal, about 40 s on macOS); its checkpoints are kept apart under `target/e2e-run/live`.
The native-shell check (section 3.3) is written; its first run waits for a release zip with the
user's app quit. Open: the Windows run and that first native-shell run.

## 10. Decisions

Answered by the user on 2026-12-16 (D1–D4) and 2026-12-17 (D5–D9).

| # | Decision | Answer |
| --- | --- | --- |
| D1 | Where the harness lives | In the repository, behind the Cargo feature `e2e`; release builds do not include it. |
| D2 | Live lane usage | Use as little quota as possible; run mainly with opencode free models. Paid CLIs only when asked. |
| D3 | When it runs | Not in the release PR CI. It runs only when someone asks for it. |
| D4 | Reference flow and restarts | The normal flow is the reference. Script shortcuts start from a chosen step (section 4), so a run stopped for a fix resumes at that point. |
| D5 | `discard_update_job` setup | A step may write the leftover start-job record a crash leaves, as the S9 crash step prepares its state. |
| D6 | `next_phase` | A UI path first, else the step writes `phase-chain.stop` (the marker the Room's Stop writes). No UI path keeps it until Phase 1 is merged, so the step writes it. |
| D7 | Native-shell title | The window title is `AgentConductor`; the version is checked in the bundle's `Info.plist`. |
| D8 | Native-shell quit | The real Quit through `osascript`, with Automation permission granted once. |
| D9 | AgentConductor already running | The check refuses to start; the user quits the app first. |
