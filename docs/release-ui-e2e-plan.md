# Release UI end-to-end test plan

Status: **draft for approval** (GitHub #1312). Nothing below is implemented yet. Implementation
starts only after this plan is approved.

## 1. Goal

Every release is currently checked by hand with this walkthrough:

1. Create a workspace, or open an existing one.
2. Add a goal.
3. Let the agents plan and run it (orchestration).
4. Add a second goal.
5. Exercise every feature from the UI.

This plan replaces the manual walkthrough with an automated scenario suite. The suite drives the
**real UI** against the **real backend** on macOS and Windows. Every release PR runs it, and its
report blocks the tag when a scenario fails.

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
  - It is compiled only with a Cargo feature `e2e`, so the shipped binary does not contain it.
    This is decision **D1** in section 9.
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
  - The bridge seam covers both platforms with the same scenarios, and CI runs it headless.
  - Section 3.3 adds a small native-shell check.

### 3.2 Agents: deterministic fixture CLIs by default, a live lane on request

**Default (CI and local): fixture agents.**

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

**Optional live lane (`--live claude,codex`).**

- It uses the real CLIs with the logins already present on the machine.
- It runs one small goal (two tasks, one docs change and one test) on a throwaway repository,
  with a time limit and a task limit.
- Claude runs it locally before tagging. It never runs in CI, because CI has no credentials and
  must have none.
- It skips with a clear reason when a CLI is missing or not logged in.
- Its results are marked `live` in the report.
- Quota use is decision **D2** in section 9.

**Isolation.**

- Each run gets a temporary home, desktop root, settings and repository.
- It never touches the user's workspaces or the running app (`/Applications/AgentConductor.app`).
- It makes no network calls outside the live lane. The update check uses a local stub release
  feed.

### 3.3 Native shell check (small, per release)

The packaged app opens in an isolated home. The check confirms:

- the window opens
- the title shows the release version (`0.2.N.0`)
- the window position is restored on the next launch
- quitting leaves no process behind

On Windows this runs in CI against the packaged zip. On macOS, Claude runs it locally after the
release build. Nothing else needs the native window, because the main lane covers behavior.

## 4. Scenario list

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

## 5. Implementation outline

| Piece | Location | Notes |
| --- | --- | --- |
| Harness subcommand | `src/ui/harness.rs` (feature `e2e`) | `Room` and `route` over local HTTP, a token check, `GET /state` and `POST /shutdown` |
| Runner and helpers | `tests/e2e/run.cjs`, `tests/e2e/lib/*.cjs` | Chrome over the existing CDP helper; step logging; screenshots |
| Scenarios | `tests/e2e/scenarios/S*.cjs` | One file per scenario; shared fixtures |
| Fixture agents | `tests/support/*` (existing) plus a `scripted_agent` mode list | No real network |
| Stub release feed | Served by the harness | Used by S7 update checks |
| Coverage inventory | `tests/e2e/coverage.json` plus a Rust test that compares it with the dispatcher | Fails on an uncovered kind |
| CI job | `platform-validation.yml`, release PRs only | macOS and Windows; follows the batched-CI rule |

The 300-line limit for source and test files and the existing layout tests apply to every new file.

## 6. How to run it

Local (macOS or Windows):

```bash
cargo build --features e2e --tests
node tests/e2e/run.cjs                  # all scenarios, fixture agents
node tests/e2e/run.cjs --scenario S4    # one scenario
node tests/e2e/run.cjs --live claude    # adds the live lane with the installed Claude CLI
node tests/e2e/run.cjs --keep           # keep the temporary workspace for inspection
```

Release flow:

1. The release PR CI runs the fixture suite on macOS and Windows, next to the existing validation.
2. Before tagging, Claude runs the live lane locally and runs the macOS native-shell check.
3. Claude tags the release only when the suite is green. The existing screenshot check still runs
   right before the tag.

Target time: about 15 minutes per OS for the fixture suite.

## 7. Reporting

Each run writes `target/e2e-report/<version>-<os>/`:

- `report.json`: for each scenario and step, the status, duration and failure message.
- `report.html`: a readable summary with a screenshot after each scenario and at every failure.
- `console.log`: page console errors (any error fails the step) and the harness log tail.
- On failure: the DOM snapshot, the backend `/state` and the temporary workspace path. With
  `--keep`, the workspace is kept.

In CI the report folder is uploaded as a workflow artifact. Claude then posts a short summary to the
release PR: each scenario's pass or fail, the duration, and links to the artifacts. The live-lane
result is posted as a separate comment marked `live`. A failed scenario blocks the tag, as a failed
test does today.

## 8. Phases

| Phase | Content | Done when |
| --- | --- | --- |
| P1 | Harness, runner, fixture agent scripts; S1, S3, S4, S5 happy path; report | Goal 1 runs end to end through the UI on both operating systems in CI |
| P2 | S1b, S2, S6–S10; coverage inventory and its check | Every dispatcher kind is covered or exempted |
| P3 | Live lane; native-shell check; PR summary | Used for one real release |

## 9. Decisions to approve

| # | Decision | Proposal |
| --- | --- | --- |
| D1 | Where the harness lives | Behind the Cargo feature `e2e`, so the shipped binary does not include it. The main lane then tests a test build of the same source. The native-shell check covers the packaged binary. |
| D2 | Live lane quota | Before each release, one small goal per installed CLI, run locally by Claude with a time and task limit. It never runs in CI. |
| D3 | CI cost | Run the suite on release PRs only, which follows the batched-CI rule. Feature PRs keep the current checks. |
| D4 | Scope of P1 | Start with the Goal 1 happy path (S1, S3, S4, S5), then widen. |
