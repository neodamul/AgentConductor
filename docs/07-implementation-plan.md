# Implementation plan and TDD

> Current scope (#940): the postponed alternate Rust UI and its dedicated validation have been removed. Earlier migration checklists below are historical and must not be scheduled or executed.

## Stable release 0.1.30 checklist (2026-10-19)

- [x] Plan: confirm the latest main commit and verify that `v0.1.30` is unused remotely.
- [x] Task: update the public README, English/Korean Markdown manuals and release notes for the changes since `v0.1.24`.
- [x] Verify: render both offline HTML manuals with the Rust CLI; run local all-target tests (serial run passed), Clippy, formatting and release-package tests. The first parallel run hit a transient document-edit race and test contention; isolated targets and the final serial run passed.
- [x] Verify: local Python packaging suite (38 tests) and macOS optional native UI tests/checks/Clippy passed.
- [x] Verify: macOS and Windows release workflow builds and publishes both checksummed packages from the exact tagged source (run [39235764717](https://github.com/neodamul/AgentConductor/actions/runs/39235764717); both validation and native-package jobs passed).
- [x] Complete: publish stable [v0.1.30](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.30) with macOS and Windows archives and `SHA256SUMS`; packaged manuals include both Markdown and rendered English/Korean HTML. GitHub asset SHA-256 values: macOS `4b10601eccbd70ef4e7b5d8bf9868d1f3c6f2955764f9a4686231abc1c777fc9`, Windows `4d159d7cbd2719e3dbd5a6a466558677d4bb1c466b524599e5ca1e94192d4bee`.

Release scope: the published app is the current `main` desktop product. The separate Rust-native UI migration remains in progress and is not represented as complete by this release.

## Stable release v0.2.0 — final recovery and publication (2026-11-11)

- [x] Plan: release only after every issue in milestone 0.2.0 was closed; keep the separately postponed Rust-native UI migration outside this release.
- [x] Task: stabilize #742's headless Chrome regression with load-aware CDP navigation in PR #764; merge at `65c7e9e057819df68e8986ca5fe9f4f743754228`. Correct the release checklist to reflect the postponed native UI scope.
- [x] Verify: the focused #742 test passed three consecutive local runs; `cargo fmt --check`, warning-denied Clippy, all 45 Python package tests, screenshot verification, manual/release documentation suites and the explicit milestone readiness gate passed.
- [x] Verify: release workflow run [42973629043, attempt 2](https://github.com/neodamul/AgentConductor/actions/runs/42973629043) passed screenshot/readiness, macOS and Windows validation, exact-package execution and publication.
- [x] Verify: downloaded macOS and Windows ZIPs match the published `SHA256SUMS`; each package's internal binary checksum passes; both manifests name source commit `65c7e9e057819df68e8986ca5fe9f4f743754228`; Markdown and rendered English/Korean manuals match the tagged source (normalizing Windows CRLF).
- [x] Complete: published stable [AgentConductor v0.2.0](https://github.com/neodamul/AgentConductor/releases/tag/v0.2.0) with macOS Apple silicon and Windows x86_64 packages, checksums, dependency licenses, SBOM, screenshots, README and offline English/Korean manuals. Issue #765 is closed; the 0.2.0 milestone has no open issues.

## Stable release 0.2.0 — UI issue batch (2026-11-11)

- [x] Plan: use the approved mock as the source of truth and consolidate Codex's #740–#743/#749/#752 fixes with Claude's #750/#751/#753 changes into one issue-linked PR to avoid separate platform-CI cycles.
- [x] Task: fix #740–#743, #749 and #752 on `codex/issue-740-752-ui`; merge that branch at head `92bca622` into the current-main-synced Claude branch. The merge keeps each issue's existing source, test and wiki changes together.
- [x] Task: implement #750/#751/#753 in the combined branch, including the final plan-source visibility correction from `eeb4a60e`. Trim the extra trailing blank lines from `startup.html`.
- [x] Verify locally on the combined tree: 7 Rust tests across 6 suites; Goal text and menu runtime tests; 72 menu checks across 840/1280 × light/dark; #752's eight-case dialog matrix; tool-decision, permission-denied and Phase-pick simulator cases; and two plan-source parity cells (0 element differences). `git diff --check` passes. The shared `src/ui/room.js` (482 lines) and `tests/design_parity/spec.cjs` (421 lines) still exceed the 300-line goal and must be split under the existing source-layout work before final delivery.
- [x] Complete: #745–#748 were already implemented in merged PR #739/main commit `f2cc86fe`; added verification notes and closed all four issues.
- [x] Complete: #382 was merged in PR #758 at `7c1cc097`; verified closed.
- [x] Complete: PR #756 merged at `d530a9d7`; its combined tree includes Codex PR #757's head `92bca622`. GitHub closed #740–#743, #749–#753 from the merged PR references.
- [x] Verify: fix the #749 screen-walk fixture to start idle, wait for startup readiness, and open the Room through the existing action. The exact-head macOS/Windows CI batch `42952073854` passed; local Rust wrapper passed three consecutive runs. Merged in PR #760 at `45640aa8`.
- [x] Task: update the public README gallery and English/Korean manuals to identify the current 0.2.0 screenshot set; remove the installed-app capture that exposed a user-specific goal. Confirm the remaining images against the 0.2.0 UI and record the whitespace-only startup markup change without recapturing.
- [x] Verify: regenerate both offline HTML manuals with `cargo run --release --locked -- manual render`; `manual_renderer` and `public_docs` pass (7 tests). Screenshot freshness is checked after this documentation commit.
- [x] Complete: #744 was closed by the owner after recording that the unclicked tool-wait, permission-denied, and New Goal actions were covered by automated evidence and would not block this release. Native phase picking and safe delete-cancel behavior were recorded separately.
- [x] Complete: per the operator's later decision, the separate Rust-native UI migration is postponed. Its 10 open issues (#189, #226, #257, #283, #310, #345, #346, #348, #372, #374) stay outside the 0.2.0 release scope; this release covers the current `main` desktop product.

### Stable release 0.2.0 — documentation artwork and About mark (2026-11-11)

- [x] Plan: use approved Goal UI mockups in public README/manuals only with clear sample-data preview labels; identify runtime captures separately.
- [x] Task: refresh live workspace screenshots with a read-only demo coordinator so the UI contains no coordinator-unavailable warning; sync the About dialog's embedded mark to `src/ui/assets/ac-64.png`.
- [x] Task: add approved workspace and light/dark task design previews to README and both Markdown manuals; regenerate the committed offline HTML manuals.
- [x] Task: record artwork provenance, icon parity, screenshot warning regression and cross-PR conflict in the LLM wiki with source fingerprints.
- [x] Verify: About icon byte-parity and cross-theme/viewport UI checks pass; fresh workspace captures contain no coordinator warning; offline manual generation, `manual_renderer` and `public_docs` pass locally.
- [x] Complete: keep the approved design previews and current runtime captures clearly distinguished in public documentation; published stable v0.2.0 after the final recovery gate above.
## Stable release 0.2.0 — native tool-decision modal bug #382 (2026-11-11)

- [x] Plan: keep the R-151 → BG-106 → SF-138 → UC-141 → FR-136 → QAS-147 → DD-160 trace; route deferred and approved-refresh decisions through the current modal while preserving exact evidence, revision, busy guards, defer, Cancel and event payloads.
- [x] Task: added failing Rust accessibility-tree regressions for deferred and approved-refresh confirmation, split `room_actions.rs` below 300 lines, and removed the duplicate inline renderer.
- [x] Verify: focused modal, eligibility, action-payload, and source-layout suites pass (17 tests); `cargo fmt --check` and warning-denied Clippy pass; full native-feature Rust suite passes (277 passed, 2 ignored across 67 suites). Touched Rust files remain below 300 lines.
- [x] Complete: merged as PR #758 to main at `7c1cc09743ed5c3089389fcea21986a94c11e7c5`; verified issue #382 closed.

## Reconciled current baseline (2026-10-11)

- [x] Plan: review Claude source `318f930`, added/amended R-36–59 and trace through DD-65; preserve original constraints and latest task/release policy.
- [x] Task: fetch and fast-forward the clean canonical checkout from `36d3420`; prior Codex corrections are already in history, not replayed.
- [x] Verify: 16 focused local tests (plan size, roles, slugs, settings sharing, 500-line layout) passed.
- [x] Verify: preview.6 has actual macOS/Windows ZIP assets and checksums; latest source CI 38112177633 jobs were not started because of GitHub account billing/spending limits.
- [ ] Complete: R-55–59 remaining increments and native acceptance; refer to the slug checklist below.

Detailed review: [requirements reconciliation](../knowledge/wiki/requirements-reconciliation-2026-10-11.md).
The historical checkpoints below retain their original scope and do not describe current implementation status.


Historical DD-41 checkpoint: modular source/test separation, 2026-10-10. Full macOS
regression: 213 passed, 0 failed, 9 ignored; 57 suites. Files are bounded at 500 lines.
Canonical development checkout is `USERHOME/Development/AgentConductor`.
Platform CI `38038926444` on `0ab97d8` is terminal: macOS passed; Windows tests and
formatting passed, but Clippy rejected two `&PathBuf` fixture parameters. These are
corrected to `&Path`; native Windows verification of this checkpoint remains pending.
Previous checkpoint details below retain their original source scope.

Current status: full product under development. Cross-agent reconciliation on 2026-10-10
confirmed remote `2211ba3`, 19 commits after the preceding Codex checkpoint `3eb669c`.
CI `38037224504` on `bbabefe` completed: macOS passed; Windows built successfully,
including passing Job Object containment and WebView2 smoke tests, but failed
`gates::simultaneous_callbacks_cannot_consume_one_human_approval_twice` during directory
cleanup with Windows error 32. The reopened SQLite store must close before cleanup.
The following historical checkpoint remains evidence for its original source only.

Latest earlier verified slice: Claude Code CLI
integration (subscribed native sessions, guarded three-worker workflow and a read-only
Claude planning coordinator), based on continuation checkpoint `cff4646`.
Reviewed on 2026-10-10. The latest full regression passed 201 tests, with 8 ignored and
0 failures across 51 suites. The ignored live Claude tests (`native_claude`,
`native_claude_workflow`) passed separately against a claude.ai-subscribed CLI.
The existing-agentmemory-daemon test passed separately at the preceding transport checkpoint;
it was not repeated in this slice.
Clippy with warnings denied, formatting and whitespace checks passed at that implementation checkpoint.
Evidence: `.agentconductor/verification/cooperative-continuation/`,
`.agentconductor/verification/cooperative-recovery/` and
`.agentconductor/verification/cooperative-exit/`, with preceding worker/transport
checkpoints retained separately.

The native macOS interface has been exercised with controlled CLI fixtures, including
human review, team briefing and status lights. This does not establish authenticated
all-provider acceptance or native Windows support. The latest observed CI run,
`38027108692` on `c4f6291`, completed with macOS success and a Windows build failure
(E0425: Unix-only `process::run_controlled_async`, plus four platform warnings).

### Current checkpoint and remaining acceptance

### Cross-agent continuity and Windows cleanup (2026-10-10)

- [x] Plan: reconcile Claude handoff with committed source, agentmemory and actual CI.
- [x] Task: preserve the preceding Codex working changes in a named Git stash; fast-forward to `2211ba3` without replaying the already integrated continuation code.
- [x] Task / Red: Windows CI failure at `tests/gates.rs:172`; simultaneous approval assertions passed before cleanup failed.
- [x] Task / Green: explicitly drop the reopened SQLite store before cleanup.
- [x] Verify: focused macOS gate regression (4 passed, 0 failed, 0 ignored).
- [x] Verify: native Windows CI for the cleanup correction (windows-latest CI 38056911056 and Release run 38069707257; `gates` passes on Windows).
- [x] Complete: preserve source/CI evidence and shared agentmemory handoff (`mem_mv25cgtz_2a8a07bee3cc`).
- [x] Verify: Rust formatting and whitespace checks.

Cross-agent handoff procedure: [development continuity](12-development-continuity.md).
The Windows CI result above supersedes the older Windows build-failure observations below.

| Area | Verified checkpoint | Remaining work |
|---|---|---|
| Rust execution and review | Parallel subprocess fixtures, shared workspace default, optional worktrees, durable SQLite state, diff/test evidence and exact candidate approval | Authenticated multi-provider end-to-end acceptance and platform containment |
| Sessions and account limits | Session controls, restriction/reset scheduling, reviewed per-agent fallback contracts, actual Codex quota observation and claude.ai-subscribed Claude CLI generation, exact-session resume and concurrent-session isolation (`tests/native_claude.rs`), and a three-worker guarded Claude validate/run/approve/merge workflow (`tests/native_claude_workflow.rs`); missing-file Read/Edit is a per-call deny, not a worker abort | Native fallback registration acceptance, Claude headless quota capture and complete provider model/session coverage |
| Native macOS interaction | Setup-to-merge fixture, read-only three-session briefing, green/yellow/red indicators and running pulse | Live provider interaction, expired-approval presentation, OS reduced-motion and sustained resource checks |
| Cooperative agentmemory | Typed ledger/transport, real daemon round-trip, custom bootstrap, checkpoint polling, quiescent exit and completed pause/handoff crash recovery with explicit resume, and pending/accepted rework continuation after interruption | Automatic memory collection, worker authentication, company CLI acceptance, continuation across reassignment and automatic reviewed-target handoff |
| Knowledge assets | English source-linked wiki, development observations and local memory fallback | Live worker lesson/wiki ingestion, source revalidation and native knowledge interaction |
| Windows and releases | Committed development handoff and actual Windows CI failure evidence | Portable runtime, native Windows UI, verified packaged binaries, license closure and private macOS/Windows Release |
| Overall supervision | Deterministic Rust coordination and factual team briefing | Fine-grained idle/unresponsive policy and optional designated AI coordinator lifecycle |

### Claude CLI integration and native app acceptance (2026-10-10)

- [x] Verify: `claude` CLI subscribed login; live stdin/stream-json session, exact `--resume` and concurrent-session isolation (`tests/native_claude.rs`).
- [x] Task / Red/Green: guarded workers aborted when Claude read a not-yet-created file; missing-path Read/Edit is now a per-call deny after ancestor inspection.
- [x] Verify: live three-worker guarded Claude validate/run/diff/approve/merge workflow (`tests/native_claude_workflow.rs`).
- [x] Task / Red/Green: Claude can be the planning coordinator through the pinned guarded template restricted to `Read,Grep,Glob` with MCP/slash commands disabled; altered or unverified profiles stay refused.
- [x] Verify (native app, accessibility automation): workspace setup, Claude profile capability edit, Claude-coordinated plan, plan edits (reassignment), exact plan consent, Agent Room auto-open and per-request tool approval.
- [x] Plan: R-30 → BG-13 → SF-25 → UC-22 → FR-17/NFR-13 → QAS-23 → DDR-01/09 → DD-32 (live tool decisions); functional/non-functional analysis (`04b`) and design drivers (`05b`) added for the full trace.
- [x] Task / Red/Green: guarded workers hold a human-gated callback open (`AGENTCONDUCTOR_TOOL_DECISION_WAIT_SECS`, default 600 s); `tool-approve`/`tool-reject` decide through the ledger while the run is active; approval runs the exact input once in attempt 1, rejection denies only that call (`tests/live_tool_decision.rs`).
- [x] Task / Red/Green: native acceptance found the Agent Room did not list ledger-only live requests (Red: empty `tool_requests`); the snapshot now includes pending requests of running tasks for the current attempt.
- [x] Task / Red/Green: identical commands in later tool calls (or resumed attempts) collided with consumed/approved ledger entries and waited until timeout (Red reproduced with a read-only repeated command); live requests now carry the CLI tool-call identifier.
- [x] Task / Red/Green: Room live approvals were disabled and refused while the Room-resumed coordinator occupied the job slot; live approve/reject now decide synchronously with the Room executable (`tests/live_tool_decision.rs`, 5 tests).
- [x] Verify: native macOS app with three Claude Code workers — Claude-coordinated plan, plan edits, exact consent, live approvals from the Agent Room consumed in the same attempt, coordinator loss recovered (absence verified) and resumed, candidate `917074f` reviewed (3 tests exit 0), approved and merged; repository clean.
- [x] Plan: R-31 → BG-13 → SF-26 → UC-23 → FR-16/NFR-02 → QAS-24 → DDR-02 → DD-33.
- [x] Task / Red/Green: planning runs in a disposable tracked-files snapshot (`Repository::export_tree`, no symlinks/submodules/untracked/ignored files) outside the repository; the snapshot is removed and HEAD, status and the ignored-file listing must be unchanged. Unverifiable coordinators are accepted (`coordinator::planning_args`); verified templates keep their restrictions. A hostile mock planner that deletes and writes files leaves the target untouched (`tests/planner.rs`).
- [x] Verify: modal dialogs are exposed to accessibility — with the discard dialog open, `AXFocusedUIElement` is the "Keep editing" button inside the labelled dialog group within the web area; the earlier "page disappears" observation was a traversal-tool artifact over inert background content. Approved tool requests no longer offer "Review & allow" (6fc77b6). Duplicate values reported for dynamic task cards remain a tooling observation, not a confirmed defect.
- [x] Plan: R-32 → BG-13 → SF-27 → UC-24 → FR-18/NFR-10 → QAS-25 → DDR-07 → DD-34.
- [x] Task / Red/Green: Korean goals round-trip into the planning prompt and plan; polling and the Cmd+Enter shortcut never act during input-method composition (`tests/korean_input.rs`).
- [x] Verify: Korean (IME) text entry in the native macOS app with the system 390 Sebeolsik input method — virtual key codes typed 300 ms apart across 1-second polls composed exactly `안녕 하세요` in the goal field, and Save stored the identical UTF-8 (`ec9588eb859520ed9598ec84b8ec9a94`). Synthetic `keystroke` text bypasses the input method and is not a valid IME test.
- [x] Verify: complete native-app run through review, approval and merge with Claude workers (see live decision verification above).

### Workspace back navigation (DD-39)

- [x] Plan: R-33 → BG-09 → SF-28 → UC-25 → FR-19/NFR-10 → QAS-26 → DDR-07 → DD-39.
- [x] Task / Red/Green: titlebar "Back to run" and "Discard changes" with confirmation; view-only discard (`tests/workspace_navigation.rs`).
- [x] Task / Red/Green: persistent `last_run` link so saving the workspace never orphans the current run (`tests/startup.rs`); sticky, legible titlebar actions.
- [x] Verify: native app — Korean goal edit, Discard changes → confirmation (focus on Keep editing) → saved goal restored, `startup.json` byte-identical; Back to run covered by the startup flow test. Regression 208 passed.
- [x] Complete: wiki asset, log and agentmemory.

### Windows default desktop launch (R-23 / DD-38)

- [x] Plan: R-23/BG-10/SF-20/UC-17/NFR-10/NFR-11/QAS-18/DDR-03/DDR-08/DD-38; no-argument native startup must work without HOME.
- [x] Task / Red: selection regression failed with the former HOME-only error (1 passed, 1 failed).
- [x] Task / Green: pure nonempty HOME selection, Windows-only USERPROFILE fallback and no-argument CLI wiring.
- [x] Verify: macOS selection tests (2), CLI/startup/layout regression (8) and all-target Clippy; precedence and empty/missing values covered.
- [x] Verify: native Windows startup without HOME and with empty HOME; sequential window cleanup enforced (`windows_shell`, windows-latest CI 38056911056 and Release run 38069707257).
- [x] Complete: source-linked wiki and shared agentmemory checkpoint prepared; native Windows acceptance remains open.
- [x] Complete: implementation committed as 0308003 and pushed with 6ccd4bf.
- [x] Verify: native Windows results superseded by green windows-latest CI 38056911056 and Release run 38069707257.

### Native package prerequisites (R-24 / DD-27)

- [x] Plan: R-24/BG-10/SF-20/UC-17/QAS-18/DDR-03/DDR-08/DD-27; README support notes and manifest must disclose the native platform runtime.
- [x] Task / Red: both package target cases failed because their desktop runtime was absent from external_requirements.
- [x] Task / Green: Windows WebView2/macOS WebKit requirements in manifest and corrected public README support notes.
- [x] Verify: seven Python package/smoke contracts pass; README wording matches the native shell branches and initialization error. Native Windows execution remains separately gated.
- [x] Complete: wiki (`native-release-packaging`), agentmemory and commit/push.

### Missing upstream license texts (R-24 / DD-27)

- [x] Plan: R-24/BG-10/SF-20/UC-17/QAS-18/DDR-03/DDR-08/DD-27; native Windows CI 38040929721 failed on missing webview2-com license text after release compilation succeeded.
- [x] Task / Red: omitted WebView2 crate text regression failed before package output with the same CI error.
- [x] Task / Green: retained official MIT copies bound to exact package/version/SPDX, VCS commit and SHA-256; no packaging-time network or generic substitution.
- [x] Verify: seven Python packaging/smoke contracts and source-layout enforcement passed; actual offline closure resolves 42 macOS and 108 Windows dependencies.
- [x] Task / Red: CI 38041844312 Windows Rust tests passed, but packaging contract refused the checkout-converted license hash.
- [x] Task / Red/Green: actual Git autocrlf checkout preserves retained upstream license bytes (`.gitattributes` `-text`; contract fails without it, passes with it).
- [x] Verify: native Windows package execution after the byte-preserving checkout fix (Release run 38069707257 `native-package` on macOS and Windows (exact packaged binary; shared and worktree three-worker runs, diff/tests, unapproved-merge refusal, approved merge)).
- [x] Complete: source-linked upstream-license wiki, shared memory and 6ccd4bf committed/pushed; CI 38041844312 is in progress.

### Packaged native workflow acceptance (R-24 / DD-27)

- [x] Plan: existing R-24/BG-10/SF-20/UC-17/QAS-14/QAS-18/DDR-03/DDR-08/DD-27; exact packaged executable and native platform execution evidence.
- [x] Task / Red: copied-binary integrity/refusal tests failed on the absent packaged workflow runner.
- [x] Task / Green: three scoped CLI workers, shared/worktree parallel runs, diff/tests, unapproved merge denial and exact approved merge through the package binary.
- [x] Task / Red/Green: actual ZIP failed on pre-1980 registry timestamps; date clamp preserves contents/execute bits and overwrite refusal. Five Python contracts passed.
- [x] Verify: actual macOS ZIP entry CRCs and archived binary checksum; 2,978,551 bytes.
- [x] Verify: exact da746b9 macOS package completed both parallel fixture modes with diff/tests, unapproved merge refusal and approved candidate merge.
- [x] Verify: native Windows packaged execution and CI archives (Release run 38069707257 `native-package` on macOS and Windows (exact packaged binary; shared and worktree three-worker runs, diff/tests, unapproved-merge refusal, approved merge)).
- [x] Complete: source-linked wiki and agentmemory (`mem_mv26gi9j_1f9a63545a04`); unit commit/push follows local checks.
- [x] Verify: retained native CI archives; published as v0.1.0-preview.1 … preview.3 with verified `SHA256SUMS`.

### Native release package contract (R-24 / DD-27)

- [x] Plan: R-24 → BG-10 → SF-20 → UC-17 → NFR-03/NFR-11 → QAS-14/QAS-18 → DDR-03/DDR-08 → DD-27.
- [x] Task / Red: missing isolated assembly API; existing script selects no Windows .exe and carries stale mockup metadata.
- [x] Task / Green: native executable name, bounded public asset selection, target-locked reviewed license closure, notices, SBOM and exact binary checksum; no wiki mutation.
- [x] Verify: two Python contract tests cover both platform names, exact binary/evidence, overwrite refusal and pre-output license rejection; native CI 38040271132 passed both platforms on da746b9.
- [x] Verify: actual macOS release package from da746b9; 5,115,648 bytes, 42 dependency notices, exact checksum and packaged --help exit 0.
- [x] Verify: Windows package and exact packaged workflow/review/merge smoke on both platforms (Release run 38069707257 `native-package` on macOS and Windows (exact packaged binary; shared and worktree three-worker runs, diff/tests, unapproved-merge refusal, approved merge)); reviewed artifacts published.
- [x] Complete: source-linked wiki and agentmemory; unit commit/push follows successful contract checks.

### Source layout limit (DD-41)

- [x] Plan: R-35 → BG-05 → SF-12 → C-04/NFR-07 → DDR-04/DDR-06 → DD-41.
- [x] Task / Red: compiled CI layout check failed on eight oversized files and three inline test bodies.
- [x] Task / Green: responsibility modules and private tests under tests/unit/; maximum source/test file is 485 lines.
- [x] Verify: full macOS regression 213 passed, 0 failed, 9 ignored across 57 suites before checkout migration; focused layout and formatting passed again in the new checkout.
- [x] Verify: CI 38039813985 on 47eb2d7 completed successfully on native macOS and Windows (build, layout, all applicable tests, formatting, Clippy).
- [x] Complete: source-layout wiki, local evidence and agentmemory (`mem_mv25wmpa_f63ae0e2a551`); Windows completion remains open.

### Application icons (DD-40)

- [x] Plan: R-34 → BG-14 → SF-29 → UC-26 → FR-20/NFR-10/NFR-12 → QAS-27 → DDR-10 → DD-40.
- [x] Task / Red/Green: dependency-free PNG data-URL encoder with size bounds (`tests/icons.rs`).
- [x] Task / Red/Green: snapshot icons for built-in providers only; custom stays letters.
- [x] Task / Red/Green: macOS NSWorkspace icon resolution (live test passed); Windows executable icon extraction implemented, unverified.
- [x] Task / Red/Green: workspace and Agent Room render icons with accessible labels.
- [x] Verify: native macOS app shows Claude, ChatGPT (Codex) and OpenCode icons in workspace and Agent Room.
- [x] Complete: runtime-icons wiki asset, index/log and agentmemory; five macOS icon tests passed on 2026-10-10.
- [x] Verify: Windows per-user install-path discovery, Win32 icon extraction and PNG encoding (`tests/windows_icons.rs`, CI 38056051105).
- [x] Task / Red/Green (Windows CI 38056911056): Start Menu shortcut discovery through `SHGetFileInfoW` for installers that do not use the fixed per-user paths; Store packages fall back to letters.

### Windows PID reuse in retained ownership records (#1143)

- [x] Plan: DD-36 and QAS-18 cover update and Goal deletion when a Windows PID is reused.
- [x] Task: Preserve legacy ownership compatibility and capture the Windows process creation time from the original handle.
- [x] Verify: Pass the local ownership regressions and add Windows fixtures for matching identity, a reused PID, and deletion with retained failed records.
- [ ] Complete: Validate the Windows fixtures in the grouped 0.2.26 release checks before closing the issue.

### Windows native port (DD-35 … DD-38)

- [x] Plan: R-23/R-24 → BG-10 → SF-20 → UC-17 → NFR-03/NFR-11 → QAS-18 → DDR-03/DDR-08 → DD-35–DD-38.
- [x] Task / Red/Green: cross-platform kernel leases (DD-35); lease tests run on macOS and Windows runners (faae6f9).
- [x] Task / Red/Green: Windows Job Object process supervisor, ownership and quiescence (DD-36); `windows_containment` passed on windows-latest (CI 38036749822).
- [x] Task / Red/Green: Windows file identity and session randomness (DD-37, f79d3a5).
- [x] Task / Red/Green: Windows WebView2 desktop shell (DD-38); `windows_shell` smoke passed on windows-latest (CI 38036749822).
- [x] Verify: Windows CI green for build, tests, fmt and clippy; packaged Windows binary smoke test (windows-latest CI 38056911056 and Release run 38069707257).
- [x] Task / Red/Green: tag-triggered `release.yml` reuses platform validation and package smoke, then only the publish job (`contents: write`) creates a pre-release with both archives and combined `SHA256SUMS` (`tests/test_release_workflow.py`).
- [x] Verify: CI 38051732098 on b1e404e passed all four jobs (both platforms' validation and packaged workflow smoke).
- [x] Complete: `v0.1.0-preview.1` published by release run 38052572665 (macOS arm64 and Windows x86_64 archives + SHA256SUMS); downloaded macOS archive and inner binary checksums verified.
- [x] Task / Red/Green: the Windows archive checksum line was CRLF, so `shasum -c` could not find it; generated package text is now written as LF bytes (contract checks no CRLF).
- [x] Complete: `v0.1.0-preview.2` (release run 38054751920, source d84b876) published; downloaded archives verify with `shasum -c SHA256SUMS`, and each package's own `SHA256SUMS` verifies `agentconductor` / `agentconductor.exe`.

### Next implementation slice — cooperative worker integration

- [x] Plan: DD-29 defines addressed checkpoint directives and local execution authority.
- [x] Inspect: identify missing worker capability/bootstrap wiring and live custom-session address binding.
- [x] Task / Red: missing capability/bootstrap fails compiled-worker tests.
- [x] Task / Green: explicit custom capability, persisted owned session, addressed worker context and checkpoint commands; retain Rust approval authority.
- [x] Verify: three compiled-worker tests cover before/during-work polling in both workspace modes, monotonic reports, addressed rework, conflicting session rejection and mandatory merge approval.
- [x] Task / Red/Green: completed pause previously created a merge candidate; reconcile clean quiescent exits to stopped/blocked instead of completed.
- [x] Verify: live worker after completed acknowledgment refuses reassignment; partial-work stop, unchanged due scheduling, explicit attempt-2 resume and stale-address rejection tested.
- [x] Verify: pending/accepted directives at clean exit block completion; relinquished attempts reject further directives.
- [x] Verify: killed coordinator after completed pause/handoff acknowledgment; live child refuses recovery/reassignment, quiescence permits stopped recovery and exact-session attempt-2 resume.
- [x] Task / Red/Green: explicit resume preserves unexpired pending/accepted rework as provenance-bound context; supersession and receipt commit in one transaction; pause/handoff is superseded without replay.
- [x] Verify: killed coordinator after accepted rework; resumed attempt 2 receives the original instruction, inspects the partial file and continues; full regression 199 passed.
- [x] Task / Red/Green: automatic reviewed-target handoff transitions with no competing writer (DD-43). Red: completed handoff left the run `stopped`; Green: `tests/cooperative_handoff.rs` — the company worker stays the owner while alive, then the reviewed fallback continues `partial` work in a new session to `waiting_approval`; the no-fallback case stays stopped (`cooperative_worker`). Full regression 224 passed / 10 ignored / 0 failed. Shipped in v0.1.0-preview.4 (CI 38071626681, Release run 38072717471 on macOS and Windows; `SHA256SUMS` verified).
- [ ] Verify: company LLM CLI acceptance, continuation across reassignment and automatic handoff reassignment.
- [x] Complete: update traced design/wiki and retain verified bootstrap evidence; full cooperative integration remains open.

No whole-product completion or release readiness is claimed. Historical checkpoints below
retain their original evidence; later verified slices refine their remaining scope.

Each task: **plan** (linked R/BG/SF/UC/QAS/DD and acceptance criteria) → **task**
(Red → Green → Refactor) → **verify** (counterexamples, integration, review) → **complete**
(evidence, report, lessons). QAS defines quality goals; tests verify them.

| Task | Dependency | DD | Tests to fail first | Completion evidence |
|---|---|---|---|---|
| T-01 Profile/plan schema | Design documents | 01/03 | Wrong task count, cycles, overlapping scopes, argv injection | Schema/boundary tests |
| T-02 SQLite state/audit | T-01 | 02 | Illegal transitions, duplicate events, stale lease recovery | Restart tests |
| T-03 Subprocess supervisor | T-01 | 04/07 | stdin EOF, stderr flood, split UTF-8, stop grandchildren | Mock process contract |
| T-04 Three parsers/resume | T-03 | 03/04/07 | Fixtures to normalized events, errors, exact sessions | Version-pinned fixtures; separate live smoke |
| T-05 Workspace/scheduler | T-02/03 | 05 | Both workspace modes, three parallel executions, fixed base, dependency blocks, scope violations | Temporary Git integration |
| T-06 Diff/test/approval/merge | T-04/05 | 05/06 | Untracked files, failing tests, unapproved/changed candidate rejection | Protected-branch before/after SHA |
| T-07 Memory/wiki | T-02 | 08/09 | Outage outbox, duplicate delivery, stale sources | Offline fallback/source checks |
| T-08 CLI E2E/release | T-01–07 | 10 | Register → three tasks → verify → approve → merge; rejection/revision | Measured QAS, license/SBOM |

Verification: rtk cargo test; rtk cargo clippy --all-targets -- -D warnings;
rtk cargo fmt --check; lockfile-based license/text checks and SBOM generation through
the packaging script. `cargo deny` is an optional additional check and is not installed
on the current host.
Unit tests use mocks/captured fixtures, not paid model calls. Record live CLI smoke separately
using existing authentication. Completion requires passing tests, tested integration candidates,
and human approval matching exact SHAs.

Trace example: R-07 → BG-03 → SF-05 → UC-04 → QAS-02 → DD-06 → T-06 →
approval_changed_head_rejected. Add actual test names and evidence during implementation.


## Open acceptance that needs external resources (2026-10-11)

The checklist below distinguishes verified implementation from external acceptance.
Each external item names the resource it needs; newly active work is tracked separately.

| Need | Items |
|---|---|
| A real company/non-steerable CLI | Live checkpoint polling and handoff acceptance with a real company CLI, company fallback chains and consent interaction |
| Codex quota (reset 2026-10-16) or a second Codex account | Codex 0.162.1 live re-run, multi-provider briefing query |
| A Windows machine with a real subscribed CLI login | Windows account-capacity acceptance; fixture CI does not prove subscription access |
| Operator OS settings changes | Live reduced-motion preference |
| Product decisions requested from the user | Desktop planning without an LLM coordinator; redistribution beyond the configured fallback |

## Progress checklist

Checked items have current evidence. A foundation is not completion of the entire task.
Update this checklist after verification, not merely after writing code.

### T-01 — Profile and plan validation

- [x] Plan: requirements and acceptance criteria linked to DD-01/03.
- [x] Task: three-task schema, explicit workspace mode, DAG and scope validation.
- [x] Verify: invalid plans, path escapes, overlapping scopes, and custom profiles tested.
- [x] Complete: foundation committed; TDD evidence recorded.

### T-02 — Persistent state and audit

- [x] Plan: lifecycle, audit, and recovery requirements defined.
- [x] Task: SQLite transitions and event persistence implemented.
- [x] Verify: illegal transitions, duplicate events, and database reopen tested.
- [x] Task: workflow document, audit, and memory-outbox transactions integrated.
- [x] Verify: interrupted coordinator recovery and stale process ownership (`crash_recovery`: killed coordinator, live children, incomplete ownership evidence).
- [x] Complete: recovery scope verified and documented (manual §2.3, wiki `session-recovery`).

### T-03 — Subprocess supervisor

- [x] Plan: process contract and timeout policy defined.
- [x] Task: direct argv, cwd, stdin EOF, concurrent stdout/stderr spool, Unix process groups.
- [x] Verify: six cases cover large I/O, nonzero exit, spawn failure, timeout descendants,
  unread stdin, and forced-kill escalation.
- [x] Task/verify: explicit user stop and restart recovery (`stop_resume`, `crash_recovery`).
- [x] Complete: lifecycle controls verified; Windows Job Object containment (`windows_containment`) passes on windows-latest CI 38056911056 and Release run 38069707257.

### T-04 — CLI protocols and resume

- [x] Plan: native headless and resume commands researched.
- [x] Task: Claude/Codex/OpenCode/custom JSONL normalization and native argv builders.
- [x] Verify: synthetic contracts, malformed output, exact session selection, resume flag differences.
- [x] Task: environment/input-mode/permission profiles connected to workflow execution.
- [ ] Verify: installed-version fixtures and live CLI smoke. Claude 2.1.287 passed (2026-10-11 live Claude 2.1.287 suites (`native_claude`, `native_control`, `native_claude_workflow`, `native_claude_denial`)); Codex passed on 0.162.0, and the 0.162.1 re-run is blocked by the account usage limit until 2026-10-16 (classified correctly, `availability`); OpenCode 2.0.25 passed live (`native_opencode`: task-file turn and exact session resume, free hosted model, 2026-10-11).
- [x] Complete: supported CLI/version contracts documented with evidence (user manual Part 3: verified versions, live evidence and what is not yet verified per CLI).

### T-05 — Workspace and scheduler

- [x] Plan: shared default, optional worktrees, disjoint ownership, dependency semantics.
- [x] Task: Git candidate snapshots with a temporary index and optional worktree creation.
- [x] Verify: three Git tests cover new files, unchanged HEAD/index, scope violations, exact base.
- [x] Task: three-agent parallel scheduler and dependency propagation.
- [x] Verify: shared/worktree E2E, overlapping mock attempt intervals, failed-dependency blocking.
- [x] Complete: shared and worktree modes verified (`workflow`, packaged smoke on both platforms) and documented (manual §1.4).

### T-06 — Evidence, approval, and merge

- [x] Plan: bind approval to candidate, base, diff, and test evidence.
- [x] Task: integration candidate, coordinator tests, review artifacts, approve/reject/merge commands.
- [x] Verify: failing tests, modified files/evidence, changed target branch (`target_branch_advanced_after_approval_blocks_merge`), missing approval (`workflow`, packaged smoke).
- [x] Complete: reviewed candidate merged in mock E2E test with exact before/after SHAs.

### T-07 — Memory and knowledge

- [x] Plan: SQLite authority, memory outbox, local fallback, wiki rules defined.
- [x] Task: English source/wiki/schema assets and development progress in agentmemory.
- [x] Task/verify: outbox delivery, offline continuity, local FTS recall, HTTP mock delivery.
- [x] Task/verify: runtime lessons and source revalidation (`knowledge`).
- [x] Verify: offline continuity, delivery retries/deduplication, changed sources (`memory`, `memory_transport`, `knowledge`).
- [x] Complete: runtime memory and knowledge workflow verified.

### T-08 — End-to-end verification and binary

- [x] Plan: MVP and release evidence defined.
- [x] Verify: initial native validate/normalize binary built and smoke-tested; 35 baseline tests passed.
- [x] Task: host dependency license declaration and source-text inventory (42 packages).
- [x] Verify: registered-profile planner tests and mock CLI run → parallel tasks → evidence → approval → merge E2E.
- [x] Verify: 42 dependency license texts, notices, CycloneDX inventory, and startup resource measurement; live agent resources remain unmeasured.
- [x] Task: macOS ARM64 binary, checksum, usage examples, and release manifest.
- [ ] Complete: full user-requested product acceptance audit and final binary. Prior mock CLI release is a verified checkpoint only.

## Distribution requirements

Distribute one native executable with rusqlite bundled SQLite, without required Python/Node
sidecars. Apply release optimizations. Track OS/architecture artifacts, checksums, dependency
and license manifests as release evidence.

## Commit and push cadence

Keep commits small and reviewable. Push accumulated commits at meaningful checkpoints
or when remote review is needed; pushing after every change is not required.
This updates the earlier request to commit and push each small unit.

## T-09 — Availability, multi-session roles, and models

- [x] Plan: R-18–20 → BG-07–09 → SF-09–11 → UC-09–11 → QAS-09–11 → DD-11–13.
- [x] Task: Red tests for restriction parsing, persisted scheduling, reassignment, and model approval invalidation.
- [x] Verify: three restriction parser tests pass (explicit offsets, relative delays, ambiguous messages, multiple windows).
- [x] Task: persisted due-work execution and bounded automatic retries.
- [x] Task: multiple sessions, per-profile concurrency, account groups, and audited reassignment.
- [x] Task: native catalog query/import and session model selection/change.
- [x] Verify: five library recovery tests, binary session-control E2E, two catalog tests; native Claude/Codex metadata smoke.
- [x] Complete: CLI controls documented, 59 tests and native metadata evidence retained, agentmemory updated, release binary produced.

## Current verification evidence

- `tests/availability.rs`: explicit/relative reset, multiple windows, offset parsing, ambiguous messages.
- `tests/recovery.rs`: restart scheduling, role transfer, model approval invalidation, concurrency cap, retry ceiling.
- `tests/models.rs`: metadata-only CLI protocol mocks; malformed catalogs rejected.
- `tests/cli_workflow.rs`: exact plan consent and merge approval; CLI schedule/reassign/model/resume commands.
- `tests/workflow.rs`: shared/worktree integration, retained failures and changed evidence.
- `tests/planner.rs`, `tests/git.rs`, `tests/memory.rs`: three-task planning, temporary-index snapshots, outbox and offline recall.

The full product backlog is larger than the deliverable CLI MVP. Unchecked scope must not
be described as verified or shipped. Native metadata smoke is not live paid execution.

## T-03 follow-up — Explicit stop and resume

- [x] Plan: preserve process containment (DD-04/07), ownership, artifacts, and human review gates.
- [x] Task: Red tests for process-tree stop, stop-before-launch, and workflow stop/resume.
- [x] Task: durable stop request, interrupted attempts, and explicit resume commands.
- [x] Verify: two supervisor stop tests and two workflow stop/resume tests, including interruption during integration verification.
- [x] Complete: documented CLI controls, binary-command verification, and passing regression suite.

A human stop must terminate the owned process group, retain raw I/O and partial files,
prevent automatic restart, and revoke any candidate approval. Resume must verify the target
Git baseline and permission configuration, append a new attempt, and repeat integration
verification. Unknown/crashed ownership is a separate recovery operation.

Full completion is governed by [the requirement-by-requirement audit](09-completion-audit.md).

## T-02 follow-up — Crash ownership and leases

- [x] Plan: recover only after kernel ownership is idle and all recorded processes/groups are terminal; preserve unknown ownership for intervention.
- [x] Task: Red tests for persistent exclusive leases and symlink rejection.
- [x] Task: kernel-backed coordinator lease and durable process ownership records.
- [x] Task: explicit crash recovery and cross-run repository ownership claims.
- [x] Task: cross-run native session leases and paused-workspace checkpoint validation (DD-14).
- [x] Verify: live-owner rejection, SIGKILL lease release, absent/ambiguous process ownership refusal, and resumed evidence preservation.
- [x] Verify: killed coordinator's live children also prevent a different run; dirty-repository rejection does not create an unknown ownership claim.
- [x] Verify: native session reuse refuses live/unknown previous ownership; workflow does not spawn while leased elsewhere; shared/worktree edits block resume.
- [x] Complete: compiled CLI recovery/control verification and documented limits. Native provider generation remains a separate full-product acceptance item.

A PID or leftover lock file alone is not proof of live ownership. Keep the lock inode stable;
use an OS advisory exclusive lease rather than deleting a possibly active owner's file.
Record owned process/group identity before starting I/O collection. Recovery cannot assume
that an absent process record means the subprocess did not start.

## T-05 follow-up — Review feedback and dependency rework

- [x] Plan: R-04–07/09 → BG-02/03 → SF-02–06 → UC-03/04 → QAS-02/06/10 → DD-15.
- [x] Task: Red tests for human feedback, transitive invalidation, preserved prior attempts and refreshed dependency contents.
- [x] Task: bounded review feedback, audited rework, updated dependency context and safe worktree refresh.
- [x] Verify: shared/worktree dependency chains, failure feedback, conflicts, stop/resume and exact fresh approval (82-test regression suite).
- [x] Complete: compiled CLI controls, evidence, documentation and agentmemory update.

Changed predecessor results must be visible before a dependent retries. Preserve old
worktrees and evidence rather than resetting them in place. A refresh conflict blocks
that task with retained evidence; it must not launch a worker against ambiguous contents.

Structured coordinator review is verified below with mock subprocesses. Native provider
review contracts and enforced pre-execution permissions remain separate acceptance items.

## T-06 follow-up — Structured coordinator review

- [x] Plan: R-04/06/07/09 → BG-02/03 → SF-02/04/05/06 → UC-03/04 → QAS-02/03/05/06 → DD-16.
- [x] Task: Red tests for typed final JSON, unknown task/evidence rejection, bounded context and coordinator read-only preservation.
- [x] Task: registered subprocess review, strict proposal validation, bounded revision rounds, audited scoped feedback and retained ownership.
- [x] Verify: failure → reviewer → revised tasks → new tests → exact human approval; malformed proposals, altered evidence, stale feedback, stopped reviews and write violations.
- [x] Complete: compiled `review`/`apply-review` controls, documentation, agentmemory and audit evidence for the mock CLI contract.

Verification: `rtk cargo test` passed 96 tests (one intentionally ignored subprocess helper),
27 suites in 37.42 seconds; Clippy and formatting checks passed. Graphify extracted
234 nodes/737 edges without an LLM; CocoIndex located saved-proposal application in
CLI and workflow modules. No new runtime dependency was added. Native execution,
pre-execution permission gates, runtime knowledge and functional UI remain open.

## T-03/06 follow-up — Pre-execution approval transport

- [x] Plan: DD-17, native callback failure semantics and retained process containment.
- [x] Task: Red tests for permission request/reply, stdin lifetime, malformed output and failed callback containment.
- [x] Task: bounded bidirectional JSONL transport integrated with the existing supervisor.
- [x] Verify: mock denial creates no side effects; exact human ledger approval permits one execution; protocol failure kills/reaps owned processes and preserves raw evidence.
- [x] Complete: transport/controller/ledger component evidence and documentation; this does not complete native permission enforcement.
- [x] Task/verify: SQLite exact-request/context approvals, maximum 900-second expiry, single consumption under concurrent callbacks, central audit/outbox.
- [x] Verify: installed Claude 2.1.286 accepts SDK PreToolUse registration in metadata-only initialization; no generation prompt sent.
- [x] Task/verify: native controller preserves a permission decision owed by active work after a result frame (Red → Green).
- [x] Task/verify: durable typed human decisions, provider capability integration and actual native denial/approval (2026-10-11 live Claude 2.1.287 suites (`native_claude`, `native_control`, `native_claude_workflow`, `native_claude_denial`)).

Passing transport mocks does not prove complete R-08 enforcement. CLI profile labels,
ordinary shell hooks and post-execution integrity checks cannot substitute for native
pre-execution negative tests.

Current component regression: 107 tests passed, two opt-in/helper tests ignored,
30 suites in 37.64 seconds; native metadata test also passed separately
with `rtk cargo test --test native_control -- --ignored`. The native test is opt-in;
ordinary test discovery skips it and the existing subprocess helper. Clippy and formatting
checks pass. Graphify: 284 nodes/869 edges; CocoIndex locates the atomic consumption path.

Native metadata evidence is retained locally under
`.agentconductor/verification/claude-control-metadata-3042/process/`; stdout SHA-256
`935b6d736d8562ab968ac4a6fa440f34f46f0a00f3d3753e09e488a84857f5f1`.
Initialization succeeded, no user frames were sent, and ownership is terminal/quiescent.
`claude auth status` currently reports no login; actual generation/denial tests await
existing-subscription login. API keys are not a fallback.

## T-03/06 follow-up — Bounded worker policy and callback lifecycle

- [x] Plan: DD-18, file ownership and explicit approval boundaries.
- [x] Task: Red → Green for duplicate tool-use identities before approval consumption and requests after input closure.
- [x] Task: Red → Green for bounded tool inputs, owned edits, sensitive paths and filesystem alias rejection.
- [x] Verify: policy connected to bidirectional callback component, with pre-execution denial and retained process evidence.
- [x] Complete: component verification, local knowledge asset and agentmemory decision record.
- [x] Task/verify: production worker context binding, human CLI controls and live native denial/approval (2026-10-11 live Claude 2.1.287 suites (`native_claude`, `native_control`, `native_claude_workflow`, `native_claude_denial`)).

Regression: 116 tests passed, two opt-in/helper tests ignored, 32 suites in 38.76
seconds. Clippy with warnings denied, formatting and whitespace checks passed.
Graphify extracted 308 nodes/941 edges without an LLM; CocoIndex found the classifier
and its evaluator bridge. No runtime dependency was added. Ponytail remains guidance;
no callable Ponytail tool or installed CLI was available in this environment.

Policy tests include replacement of the workspace directory at the same path,
directory/file symlinks, hardlinks, FIFO, ambiguous paths, unsupported input fields,
bounded input, secret filenames and task ownership. The controlled subprocess test
verifies no cross-task write, no pending-command side effect, one approval consumption
and denial after consumption. It uses a mock native protocol and fixed test context;
it does not verify production workspace fingerprints or native CLI enforcement.

## T-03/06 follow-up — Worker-bound native decisions

- [x] Plan: DD-19, bounded asynchronous verification and immutable request binding.
- [x] Task: Red → Green for asynchronous control cancellation and verifier containment.
- [x] Task: authoritative context verifier derives session/workspace/plan/Git binding from stored state; ignored sensitive targets use metadata without reading contents.
- [x] Task: opt-in Claude native callback worker integration with preassigned owned sessions.
- [x] Task: operator list/refresh/approve/reject controls and distinct waiting state.
- [x] Verify: compiled mock workflow controls in shared/worktree modes, stale/expired/denied decisions, native-session retention and separate merge approval.
- [x] Complete: worker/operator implementation checkpoint evidence, wiki and agentmemory; full-product completion remains open.
- [x] Verify: actual authenticated Claude tool denial/approval and containment: scope escape terminates the owned process group before writing; human rejection denies only that call (2026-10-11 live Claude 2.1.287 suites (`native_claude`, `native_control`, `native_claude_workflow`, `native_claude_denial`)).

Verifier/transport checkpoint: 121 tests passed, two ignored, 34 suites in 43.06
seconds. Clippy, formatting and whitespace checks passed. Compiled verifier binding
tests cover both workspace modes, changed working files, unknown tasks and foreign
write scopes. Owned async tests cover stop, callback cancellation without a cooperative
stop listener, pending callback timeout and normal-exit final-frame draining.
Actual Claude metadata-only initialization passed separately in 0.90 seconds; no
generation prompt was sent. This does not prove native tool enforcement.
Graphify extracted 321 nodes/987 edges without an LLM; CocoIndex located the verifier.
No runtime dependency was added. Worker/operator mock-contract implementation is now
present; live provider enforcement remains open. The follow-up adds durable decision
epochs, exact-ID receipt lookup, exclusive approved retries, session identity checks,
stopped-state preservation and explicit rejection handling. Red → Green covers old
receipts beyond the listing limit and tampered payloads. Compiled CLI tests cover both
workspace modes, pending/consumed permissions, expiry/refresh, rejection/revision,
explicit stopped resume, changed paused workspaces and separate final merge approval.

Worker/operator checkpoint: 127 tests passed, two ignored, 34 suites in 49.61 seconds;
Clippy, formatting and whitespace checks passed. Actual Claude metadata-only control
initialization passed separately in 0.90 seconds. Graphify extracted 341 nodes/1,083
edges without an LLM; CocoIndex located exact-ID receipt reads. No runtime dependency
was added. Native tools, provider containment, runtime knowledge and functional UI
remain open in the full-product audit.

## T-03/05/07 follow-up — Live intermediate reports

- [x] Plan: DD-20, owned spool observation, independent attempt evidence and bounded local summaries.
- [x] Task: Red → Green tests observe normalized evidence before worker completion, reject malformed streams and verify final draining.
- [x] Task: bounded observer and SQLite attempt event ledger connected to both worker transports.
- [x] Verify: regression, cancellation, final records, retained raw evidence and bounded queries.
- [x] Complete: evidence, wiki and agentmemory checkpoint; native runtime proof remains separate.

Live-progress checkpoint: 131 tests passed, two ignored, 35 suites in 50.14 seconds.
Clippy, formatting and whitespace checks pass. Graphify extracted 352 nodes/1,110
edges without an LLM; CocoIndex confirmed both worker transports use the observer.
No runtime dependency was added. A deferred SQLite read-to-write upgrade conflict
was reproduced in native-worker mock rework and fixed with an immediate transaction.

## T-07 follow-up — Runtime reviewed lessons

- [x] Plan: DD-21, bounded typed promotion, repository source hashes and task-scoped handoff.
- [x] Task: Red → Green for exact promotion consent, stale source exclusion and scope/alias refusal.
- [x] Task: authoritative local assets, derived wiki/index/log, operator controls and worker context.
- [x] Verify: compiled digest/accept controls, offline next-attempt task-scoped context, changed sources, mirror alias refusal and recovery.
- [x] Complete: checkpoint evidence and wiki/agentmemory; full-product acceptance remains open.

Runtime lesson checkpoint: 134 passed, two ignored, 36 suites in 51.90 seconds.
Clippy, formatting and whitespace checks pass. Graphify: 377 nodes/1,199 edges, no LLM;
CocoIndex located worker context injection. No runtime dependency added. Staleness
uses source hashes; bounded metadata checks do not freeze filesystem paths. Native
lesson service/confidence-aware retrieval, cross-run context and UI remain open.

## T-04/09 follow-up — Native Codex subscription/session contracts

- [x] Plan: existing ChatGPT authentication, explicit session IDs, no API-key fallback and retained process evidence.
- [x] Verify: installed Codex 0.162.0 stdin/JSONL initial turn and exact session resume preserving previous context.
- [x] Verify: two actual concurrent sessions retain distinct IDs and recall their own context on resume.
- [x] Task: Red → Green for nonterminal Codex error items classified as visible warnings; terminal outcomes remain separate.
- [x] Complete: regression evidence, wiki and agentmemory checkpoint; full-product goal remains active.
- [ ] Verify: native scoped implementation, dangerous-tool containment/approval and all-provider model/session behavior.

Native Codex checkpoint: 135 passed, four ignored, 37 suites in 52.91 seconds.
The two generation tests were also run explicitly: exact context resume passed in
7.74 seconds; concurrent independent contexts passed in 7.13 seconds. Installed
version: 0.162.0. Clippy/format/whitespace checks pass. Graphify: 377 nodes/1,199
edges, no LLM; CocoIndex located the nonterminal item normalization. No runtime
dependency added. Actual risky tool/native implementation tests and functional UI
remain open; these text-turn proofs do not close R-08 or the full product.

## T-08/09 follow-up — Functional intervention room

- [x] Plan: DD-22, approved visual direction, embedded native surface and exact-state control broker.
- [x] Task: Red → Green for newer-stop preservation, stale mutation refusal, local capability enforcement, cookie collisions and artifact/env exposure.
- [x] Task: embedded Agent Room with real task/evidence/approval/session controls.
- [x] Verify: backend integration and real rendered fixture feedback/reassignment/model/resume/diff/tests/approval/merge.
- [x] Verify: native Cocoa/WebKit review rendering and Cmd-W close with process exit 0 and endpoint shutdown, using a local metadata wrapper.
- [x] Task: Red → Green for same-run native-window lease, child CLI duplicate refusal and reopen after release.
- [ ] Verify: unbundled identity and remaining availability/tool-gate interactions.
- [x] Complete: actual browser UI screenshot, public usage, wiki and agentmemory checkpoint.
- [x] Verify: UI runtime resources and final distribution/license evidence. Released v0.1.0-preview.5 macOS binary (5,313,920 bytes) running `ui-new`: main process RSS 103.2–103.3 MiB and 0.7–1.0% CPU over six idle samples (2026-10-11); WebKit WebContent/GPU helpers are shared system XPC services and are not attributed. Every release archive carries license notices, CycloneDX SBOM, binary checksum and `SHA256SUMS` (release package contracts).
- [ ] Verify: goal/profile setup and all native provider/model/permission acceptance.

Intervention room checkpoint: 142 tests passed, four ignored, 39 suites in 55.78
seconds. Clippy passes. Graphify extracted 482 nodes/1,508 edges without an LLM;
CocoIndex located the local and native control implementations. No Cargo dependency
was added. The first whole-suite attempt exposed a retained PID-based temporary-run
collision; UUID fixture paths preserve failed evidence and prevent reuse. Real browser
verification uses a named local mock fixture, not authenticated provider execution.
Native Cocoa/WebKit review rendering and Cmd-W close were verified using a local app
metadata wrapper around the same binary. The first close shortcut failed; standard
application/edit/window menus fixed it, and the updated process exited 0 with its endpoint
stopped. Bare-executable computer-use identity, quota/tool-gate UI and resource acceptance
remain open. User correction requires closing prior owned verification windows/processes
and checking their exit before replacement; stored lesson lsn_5169ce1ac0c2a86d.

### Direct native transport (DD-23)

- [x] Plan: replace loopback HTTP with an embedded native message bridge.
- [x] Task / Red: missing Room compilation failure; additional fields exposed unit-variant deserialization weakness.
- [x] Task / Green: Rust Room controller, bounded typed requests, WebKit reply handler and embedded document.
- [x] Verify: full suite, targeted final-source tests, Clippy/rustfmt; actual native feedback/resume/review/approve/merge, zero TCP listeners and exit-0 cleanup.
- [x] Complete: README and actual native screenshot refreshed; direct-native wiki evidence and agentmemory records saved; checkpoint prepared.

### Unix termination evidence (DD-24)

- [x] Plan: retain numeric exit status and termination signal as separate outcomes.
- [x] Task / Red: missing signal fields failed compilation; coordinator incorrectly reported synthetic exit -1.
- [x] Task / Green: separate optional signal in process/ownership/test/coordinator evidence; completed coordinator flag prevents signal failure appearing running.
- [x] Verify: 33 targeted tests; complete suite 144 passed / 4 ignored / 0 failed; Clippy/rustfmt. Fresh older-fixture run succeeded, so historical failure remains unexplained.
- [x] Complete: source-hashed process-outcomes wiki, completion audit and agentmemory updated; checkpoint prepared.

### Native startup workspace (DD-25)

- [x] Plan: trace R-21 through business goal, feature, use case, QAS and DD-25.
- [x] Task / Red: registry persistence/redaction/stale revisions; modified profile consent bypass, late repository baseline change and oversized settings temporary-file leak reproduced.
- [x] Task / Green: local startup controller, owned catalog/planning jobs and exact consent; repository baseline rechecked under execution lease; settings bounds checked before temporary-file creation.
- [x] Task / UI: profile cards, goal setup, editable plan review and same-window run opening; macOS JSON smart quote substitution disabled and verified.
- [x] Verify: full regression 148 passed / 4 ignored / 0 failed; Clippy/rustfmt. Actual native empty startup → custom profile registration → planning → task edits → exact plan consent → same-window run → diff/tests → candidate approval → merge → home; exit 0 and kernel absence confirmed. Final text-input correction separately verified in the rebuilt native app.
- [x] Complete: public documentation and actual screenshot, source-hashed wiki and agentmemory checkpoint (`mem_mv1ukwwx_de6b3718e639`). Graphify: 548 nodes / 1,752 edges; CocoIndex located reviewed execution. Provider-authenticated planning, dialog accessibility and OS containment remain part of the full-product audit.

### Remaining subscription quotas (DD-26)

- [x] Plan: R-22 / BG-10 / SF-19 / UC-16 / QAS-17 traced; official Codex stdio and Claude status-line metadata reviewed.
- [x] Task / Red: independent quota windows, 27% used -> 73% remaining, unknown/malformed/future/stale evidence and no context/cost inference.
- [x] Task / Green: normalized local observations, bounded Codex existing-auth metadata query and native account summary refresh.
- [x] Verify: mocked metadata lifecycle and actual Codex quota query; actual native account selection/refresh and source/reset display.
- [ ] Verify: Claude headless capture, malformed-query/timeout cleanup and measured resource bounds.
- [x] Complete: public usage docs, wiki/memory evidence and quota checkpoint; Claude/resource acceptance remains open.

### Windows continuity and GitHub Releases (DD-27)

- [x] Plan: R-23/R-24 / BG-10 / SF-20 / UC-17 / QAS-18 traced; current Unix-only runtime gaps identified.
- [x] Task / Red: actual Windows CI build failure captured; latest observed run 38027108692.
- [x] Task / Red: platform-specific cancellation, lease, recovery and path-boundary tests (`windows_containment`, `leases`, `windows_shell`).
- [x] Task / Green: portable entropy, native Windows process containment/leases/filesystem checks and desktop shell (DD-35–DD-38; windows-latest CI 38056911056 and Release run 38069707257).
- [x] Verify: macOS + Windows runners, exact packaged-binary smoke tests, licenses, checksums and support notes (Release run 38069707257 `native-package` on macOS and Windows (exact packaged binary; shared and worktree three-worker runs, diff/tests, unapproved-merge refusal, approved merge)).
- [x] Complete: committed Windows development handoff.
- [x] Complete: private GitHub Release with verified macOS and Windows assets (v0.1.0-preview.3).

### Subscription-independent supervision and per-agent fallback (DD-28)

- [x] Plan: R-25/R-26 through BG-11 / SF-21 / UC-18 / QAS-19; non-steerable company CLI and optional AI coordinator boundaries recorded.
- [x] Task / Red: restricted paid worker transfers to configured company CLI; no policy means waiting; cycle/account/model/permission rejection; ordinary errors and stops never fail over.
- [x] Task / Green: per-profile fallback, durable account restrictions, drained attempt handoff and fresh target session.
- [x] Task / UI: fallback profile/model registration, company preset action and literal policy shown in execution consent.
- [ ] Verify: actual native fallback profile/model registration and consent interaction.
- [x] Verify: local fallback contracts cover retained partial work, unavailable targets, ordinary-error/stop rejection and lost process ownership.
- [ ] Verify: native shared/worktree fallback chains, restart/reset, exact approval and consent interaction.
- [x] Complete: source-hashed wiki, memory and verified component checkpoint; full fallback acceptance remains open.
- [ ] Verify: fine-grained idle detection and optional designated AI coordinator session lifecycle.

Windows CI evidence: historical run 38022076235 on d9590d7 and latest observed run 38027108692 on c4f6291 completed with macOS success and Windows build failure. The identified Windows gap includes E0425: process::run_controlled_async is Unix-only. Native Windows execution/release remains unverified.

### Cooperative agentmemory steering (DD-29)

- [x] Plan: R-27 / BG-11/BG-12 / SF-24 / UC-21 / QAS-22; company agents publish intermediate status and pull addressed instructions before work/at checkpoints alongside native steering.
- [x] Task / Red: addressed directive validation, duplicate/expiry handling and acknowledgment transitions; tests exposed expiry rollback and missing CLI commands.
- [x] Task / Red: completed pause incorrectly produced a merge candidate; live process after handoff acknowledgment must retain ownership.
- [x] Task / Green: owned process/group absence plus exact directive reconciliation; pause/handoff exits stop partial work, unresolved directives block completion and explicit resume uses a new attempt.
- [x] Verify: five worker tests, including live acknowledgment versus process presence, same-attempt relinquishment, unchanged due scheduling and explicit resume/stale-address refusal.
- [x] Verify: sixth worker test covers actual killed-coordinator pause/handoff recovery; targeted worker/crash/stop suite passes 11 tests.
- [x] Task / Green: transactional typed local ledger, checkpoint CLI polling/acknowledgment and bounded intermediate reports consumed by team briefing.
- [x] Task / Red/Green: bounded loopback REST publish/exact-ID read/import, shared outbox transport, receipt validation, EOF handling and capped pending batches.
- [x] Task / Green: explicit custom profile capability, owned session before launch and worker prompt/environment bootstrap.
- [x] Verify: compiled non-steerable workers voluntarily poll before/during work in shared/worktree modes; conflicting returned sessions fail and merge still requires approval.
- [x] Task / Green: memory discovery/import (DD-44: `memory-discover`, scoped to each task's current address via the agentmemory 0.9.29 `GET /agentmemory/memories?agentId=…` contract; fixture test plus real local daemon on 127.0.0.1:3113) and handoff-driven scheduler transitions (DD-43). Full regression 225 passed / 10 ignored / 0 failed. Shipped in v0.1.0-preview.5 (CI 38074563237 after a Windows cold-start timeout fix in the containment test; Release run 38075480798; `SHA256SUMS` verified).
- [x] Verify: eleven regular cooperative tests and five transport tests; local ledger/compiled CLI, restart/idempotency, contention, expiry, plan supersession, progress/briefing and namespace separation.
- [x] Verify: real configured local agentmemory daemon; typed directive/ack/progress round-trip, duplicate import, briefing source, confirmed outbox delivery and unchanged workflow authority on a controlled fixture.
- [ ] Verify: live company CLI checkpoint polling, individual worker authentication and human permission boundaries.
- [x] Complete: local checkpoint protocol documentation, source-hashed wiki and architecture memory evidence. Full cooperative steering acceptance remains open.

### On-demand team briefing (DD-30)

- [x] Plan: R-28 / BG-12 / SF-22 / UC-19 / QAS-20; factual bundle separate from optional LLM prose.
- [x] Task / Red: missing briefing/read-only API failed compilation; all-session coverage, stale/conflicting reports, missing-run refusal and state invariance tested.
- [x] Task / Green: read-only SQLite snapshot, event observation timestamps, separately observed process presence, bounded source reports and shared CLI/native request.
- [x] Verify: actual native three-session briefing, restriction/error/stop evidence, CLI/native parity, foreign/future report handling and concurrent snapshot consistency.
- [x] Verify: exact-ID agentmemory progress import appears in briefing with its real source on the configured-daemon fixture.
- [ ] Verify: active multi-provider session query, tool approval expiration and automatic live worker report collection.
- [x] Complete: public usage, source-hashed wiki and checkpoint memory evidence; automatic cooperative worker integration remains open.

### Agent status lights (DD-31)

- [x] Plan: R-29 / BG-12 / SF-23 / UC-20 / QAS-21 mapped.
- [x] Task: green/yellow/red indicator, running pulse, textual labels and stable list rendering.
- [x] Verify: actual simultaneous waiting/failed/running states and two-frame native pulse; static mapping/reduced-motion checks; UI stop and owned-process cleanup.
- [ ] Verify: live reduced-motion OS preference and pulse continuity during quota observation changes.
- [x] Complete: public usage and source-hashed checkpoint evidence; remaining acceptance stays open.

Quota/fallback/status checkpoint: final full regression 162 passed / 4 ignored / 0 failed across 43 suites in 96.16 seconds; Clippy, formatting, whitespace and JavaScript syntax checks passed. Local evidence: `.agentconductor/verification/quota-fallback/`. Actual Codex quota refresh used existing CLI authentication and no generation; private account observations remain local. Native status fixture reached stopped through UI and all five owned PIDs were kernel-absent after exit-0 cleanup. Graphify: 1,129 nodes / 2,601 edges without an LLM; CocoIndex structural grep located apply_fallbacks. No runtime dependency was added. Ponytail capabilities are not exposed in this session; no execution claimed.

Team briefing checkpoint: full regression 169 passed / 4 ignored / 0 failed, 44 suites, 99.32 seconds; Clippy/format/JS syntax passed. Native Brief team returned three real retained fixture sessions; revision and SQLite SHA-256 unchanged; owned app PID 49618 exited 0 and kernel absence confirmed. Graphify 1,160 nodes / 2,664 edges without LLM; CocoIndex located read_only_snapshot. No Cargo dependency added. CI run 38023847399 completed: macOS all checks passed, Windows build failed. Live agentmemory collection/directive acknowledgment and native Windows remain unfinished.

Cooperative checkpoint verification: final full regression 177 passed / 4 ignored / 0 failed, 46 suites, 107.05 seconds. Eight new local contract tests; Clippy all-targets with warnings denied, formatting and diff checks passed. Graphify rebuilt 1,216 nodes / 2,847 edges without LLM; CocoIndex located report_progress. No Cargo dependency added and no verification UI was opened. Agentmemory architecture decision: mem_mv1ws2a1_1df7797727b8. Live memory transport/capability/bootstrap/scheduler and native Windows remain open.

Memory transport checkpoint: 188 passed / 5 ignored / 0 failed, 47 suites, 105.23 seconds. Separately invoked existing-daemon fixture passed; actual company CLI polling remains open. Clippy/format/diff passed; Graphify 1,280 nodes / 3,021 edges, CocoIndex located remember_note. No dependency added, no daemon/UI launched. Architecture memory mem_mv1xilna_6df13588935e. CI 38025340939 terminal: macOS success, Windows build failure. Full goal remains active.

Cooperative worker bootstrap checkpoint: 191 passed / 5 ignored / 0 failed across 48 suites (66.29 seconds summed suite time, not wall time). Clippy all-targets with warnings denied, format and diff checks passed. Three new tests exercise real CLI subprocesses and authoritative local checkpoint commands; no company LLM or new daemon/UI was launched. Graphify: 1,304 nodes / 3,070 edges without LLM; CocoIndex located worker_address. No Cargo dependency added. Automatic memory collection/authentication/scheduler handoff and native Windows remain open.

Cooperative exit checkpoint: 193 passed / 5 ignored / 0 failed across 48 suites, 67.02 seconds summed suite time (not wall time). Clippy all-targets with warnings denied, formatting and whitespace passed. Graphify: 1,319 nodes / 3,099 edges without LLM; CocoIndex located exit_directive. Lesson lsn_d9c15a15246342f9 distinguishes directive completion, task completion and process exit. No dependency/daemon/UI added. Local evidence: `.agentconductor/verification/cooperative-exit/`. CI 38027108692 on the preceding bootstrap commit completed: macOS success, Windows build failure. Automatic reviewed-target handoff and full-product acceptance remain open.

Cooperative recovery checkpoint: targeted cooperative_worker/crash_recovery/stop_resume suites passed 11 tests, no failures. A real killed coordinator and live acknowledged worker validate the existing recovery implementation without a runtime change. Clippy with warnings denied, formatting and whitespace passed; the test harness explicitly reaps its coordinator on both branches. Graphify 1,325 nodes / 3,108 edges without LLM; CocoIndex located recover. No UI/daemon/dependency added. Evidence: `.agentconductor/verification/cooperative-recovery/`. The preceding full regression remains 193/5/0; no new full-regression total is claimed. Pending/accepted instruction continuation, automatic handoff and Windows/releases remain open.

### Product README and user manual (DD-42)

- [x] Plan: R-36 / BG-15 / SF-30 / UC-27 / FR-21 / NFR-14 / QAS-28 / DDR-11 mapped; first-contact questions (orchestration engine vs optional LLM coordinator, role assignment, usage-limit redistribution, prerequisites, agentmemory optional) added to R-36/QAS-28.
- [x] Task / Red/Green: `tests/public_docs.rs` (README under 120 lines, no shell blocks, screenshots, required sections; manual documents every `--help` command; manual links only shipped assets).
- [x] Verify: `public_docs` 3/3 passed; release package contracts 13/13 passed.
- [x] Complete: v0.1.0-preview.3 (Release run 38069707257: validate + native-package on macOS and Windows, publish) ships README, `docs/user-manual.md` and screenshots; both archives verified with `shasum -a 256 -c SHA256SUMS`. Full regression 221 passed / 9 ignored / 0 failed; Clippy denied warnings clean; no source file over 500 lines.

### Manual plan authoring (R-37 / DD-45)

- [x] Plan: R-37 → BG-16 → SF-31 → UC-28 → FR-22/NFR-15 → QAS-29 → DDR-12 → DD-45 (user decision 2026-10-11).
- [x] Task / Red: `tests/manual_plan.rs` failed with `unknown variant draft`.
- [x] Task / Green: startup `draft` request writes an empty three-task proposal without a job; **Write plan manually** button; README and manual updated.
- [x] Verify: draft launches no process; unfilled/overlapping drafts refused; filled draft approved by exact digest runs to `waiting_approval` with three tests; dirty tree and moved base refused. Full regression 227 passed / 11 ignored / 0 failed.
- [ ] Complete: native window check and release.

### Workspace settings and switching (R-38/R-39, DD-46/DD-47)

- [x] Plan: R-38/R-39 → BG-17 → SF-32/SF-33 → UC-29/UC-30 → FR-23/FR-24/NFR-16 → QAS-30/QAS-31 → DDR-13 → DD-46/DD-47 (user request 2026-10-11).
- [x] Task / Red: `tests/workspace_settings.rs` failed (`unknown variant pick_folder`, missing settings layout).
- [x] Task / Green: goal first, **Workspace settings** group (coordinator, repository + **Browse…**, worktrees), OS folder dialog without new dependencies, title-bar workspace menu, recent registry, in-place switch with lease handover; README/manual updated (also corrected **+ Add**).
- [x] Verify: picker selection/cancel, save without repository, plan refused without repository, switch/recent/lease release, refusal while held elsewhere and for relative paths. Full regression 229 passed / 11 ignored / 0 failed.
- [ ] Complete: native window check (macOS dialog, Windows CI) and release.

### Named workspace registry (R-40 / DD-48)

- [x] Plan: R-40 → BG-17 → SF-34 → UC-31 → FR-25/NFR-16 → QAS-32 → DDR-13 → DD-48 (user request 2026-10-11).
- [x] Task / Red: `tests/workspace_registry.rs` failed (`unknown field name`, no name field).
- [x] Task / Green: `name` in workspace config with validation, name field above the goal, `create_workspace` (slugged unique folder under `~/.agentconductor/workspaces/`), `forget_workspace` (registry only), menu by name with Remove / New workspace… / Open existing folder…; README and manual updated.
- [x] Verify: name save/limits, create twice gives distinct folders, listing by name, current cannot be removed, removal keeps files. Full regression 231 passed / 11 ignored / 0 failed.
- [ ] Complete: native window check and release.

### Release change summaries (R-41 / DD-49)

- [x] Plan: R-41 → BG-10 → SF-35 → UC-32 → FR-26 → QAS-33 → DDR-08 → DD-49 (user request 2026-10-11).
- [x] Task / Red: `tests/test_release_notes.py` failed (no script, generic `--notes`).
- [x] Task / Green: `CHANGELOG.md` with sections for preview.1–6, `scripts/release_notes.py`, publish job checks out the tag and uses `--notes-file`.
- [x] Verify: exact section extraction, missing/empty refusal, every published tag covered, workflow contract; release contracts 15/15.
- [x] Complete: preview.6 published with its CHANGELOG notes (CI 38100249588 and verify jobs of Release run 38101164095 green; the publish job was not started by GitHub because of an account billing/spending limit, so the verified CI artifacts were checksum-checked and published locally with the same notes); earlier releases' notes replaced with their sections.

Release policy (user, 2026-10-11): releases are cut only when the user asks; each feature updates the next `CHANGELOG.md` section instead.

- [x] Amendment (user, 2026-10-11): **Open existing workspace…** lists saved workspaces in `~/.agentconductor` (`saved_workspaces` / `open_workspace`; folders without `startup.json` or outside the data directory refused); Red → Green in `tests/workspace_registry.rs`.

### Explained clean-baseline gate (R-42 / DD-50)

- [x] Plan: R-42 → BG-13 → SF-36 → UC-33 → FR-27 → QAS-34 → DDR-01 → DD-50 (user request 2026-10-11; clean baseline rule kept).
- [x] Task / Red: `tests/baseline_commit.rs` failed (`unknown variant baseline_status`, no dialog).
- [x] Task / Green: `baseline_status` and revision-checked `commit_baseline` requests; dialog with reason, changed files, **Commit and continue** / **Stop** before Generate plan and Write plan manually; manual and CHANGELOG updated.
- [x] Verify: modified and untracked files listed; no commit on stop or stale revision; one commit with all changes and goal-derived message; clean repository reports nothing to commit; planning then starts from the new HEAD. Full regression 233 passed / 11 ignored / 0 failed.
- [ ] Complete: native window check and release.

### Ignore OS files and continue (R-44 / DD-52)

- [x] Plan: R-44 → BG-13 → SF-36 → UC-36 → FR-29 → QAS-37 → DDR-01 → DD-52 (user request 2026-10-11).
- [x] Task / Red: `os_metadata_files_are_ignored_locally_without_a_commit` failed (no `os_files`, no dialog guidance).
- [x] Task / Green: `os_files` in baseline status, revision-checked `ignore_os_files` writing missing patterns to the local exclude file, dialog guidance and **Ignore and continue** loop; manual and CHANGELOG updated.
- [x] Verify: nested `.DS_Store` and `._*` detected; patterns added once; no commit; non-OS file remains for decision; stale revision refused. Full regression 234 passed / 11 ignored / 0 failed.
- [ ] Complete: native window check and release.

### Visible planning progress (R-45 / DD-53)

- [x] Plan: R-45 → BG-12 → SF-38 → UC-37 → FR-30 → QAS-38 → DDR-07 → DD-53 (user request 2026-10-11, after a plan looked missing while the coordinator was still working for ~45 s).
- [x] Task / Red: `tests/planning_progress.rs` failed (no `started_ms`/`log`, no progress element).
- [x] Task / Green: `started_ms` in the stored job, `started_ms` and `log` in live and recovered job snapshots, review-area progress with elapsed time, ready notice with scroll, failure reason with log folder; manual and CHANGELOG updated. Full regression 237 passed / 11 ignored / 0 failed.
- [ ] Complete: native window check.

### Human-readable task instructions (R-46 / DD-54)

- [x] Plan: R-46 → BG-13 → SF-39 → UC-38 → FR-31 → QAS-39 → DDR-07 → DD-54 (user request 2026-10-11).
- [x] Task / Red: `tests/plan_readability.rs` failed (no section format in the planning prompt; editor 3 rows).
- [x] Task / Green: planning prompt requires labelled sections with bullets in the goal's language; instruction editor 6 rows minimum, auto-grows to 30; manual and CHANGELOG updated. Full regression 239 passed / 11 ignored / 0 failed.
- [ ] Complete: native check with a real coordinator plan.

### Agent role rules and numbered steps (R-47 / DD-55)

- [x] Plan: R-47 → BG-19 → SF-40 → UC-39 → FR-32 → QAS-40 → DDR-12 → DD-55 (user request 2026-10-11; numbered steps amendment).
- [x] Task / Red: `tests/role_rules.rs` failed (no `[roles.json]` argument, no `role` field, no table or steps).
- [x] Task / Green: `roles` module (validate, prompt section, plan check), optional `role` on tasks (omitted when absent), `plan … [roles.json]`, workspace `roles` saved and passed on Generate plan, role-aware manual drafts, step 1–3 headings, role table with Suggest defaults, role badges; README, manual and CHANGELOG updated. Full regression 242 passed / 11 ignored / 0 failed.
- [x] Amendment: role entries `{agent, model?}` (plain strings still accepted), model validated against the observed catalog, engine applies pinned models to tasks, model selectors in the role table; Red → Green `role_entries_can_pin_an_observed_model`.
- [x] Amendment: each step is its own card (Step 1 Workspace settings, Step 2 Agent roles with Save/Write/Generate, Step 3 Review the plan).
- [ ] Complete: native check with a real coordinator.

### Immediate agent registry persistence (R-48 / DD-56)

- [x] Plan: R-48 → BG-09 → SF-41 → UC-40 → FR-33 → QAS-41 → DDR-13 → DD-56 (user report 2026-10-11: added agents lost when the window was reopened).
- [x] Task / Red → Green: `tests/profile_persistence.rs`; `save_profiles` request (new `setup/profiles.rs`), coordinator/role repair, UI Use profile and Remove save at once.
- [x] Verify: agent list survives reopen, goal untouched, stale/invalid refused, coordinator and roles repaired.

### Model lists, plan retention and compact agents (R-49/R-50/R-51, DD-57/DD-58)

- [x] Plan: R-49 (amended: once on add, Models refreshes, quiet), R-50, R-51 → SF-41/SF-42 → UC-40/UC-41 → FR-34–FR-36 → QAS-42/QAS-43 → DDR-13 → DD-57/DD-58 (user reports 2026-10-11: no models in selectors; focus jumped; plan vanished after Models).
- [x] Task / Red → Green: `tests/model_catalogs.rs`, `tests/profile_persistence.rs` — catalog carry-over on save, catalog changes keep the proposal, consent compares execution views, save keeps the plan unless plan-relevant settings change, discovery only for newly added agents and silent, in-place model option refresh skipping the focused selector, compact cards.

### Shareable workspace settings (R-52 / DD-59)

- [x] Plan: R-52 → BG-20 → SF-43 → UC-42 → FR-37/NFR-18 → QAS-44 → DDR-15 → DD-59 (user request 2026-10-11).
- [x] Task / Red: `tests/workspace_share.rs` failed (`unknown variant export_settings`, no menu items).
- [x] Task / Green: `setup/share.rs` (export, preview, import), validation helpers moved to `setup/profiles.rs` (setup.rs under 500 lines), Workspace menu Export/Import with preview dialog and verification checkbox; manual, README, CHANGELOG.
- [x] Verify: no secrets/catalogs/goals/absolute repo path, `repository: "."`, LF and deterministic output; import reproduces settings, keeps local secrets/catalogs and goal, downgrades local claims unless confirmed; unknown format and stale revision refused.
- [ ] Complete: two-machine check with a real repository.

### Variable plan size and plan documents (R-53/R-54, DD-60)

- [x] Plan: R-53 (supersedes R-04's fixed three), R-54 → SF-44 → UC-43 → FR-38/FR-39 → QAS-45 → DD-60 (user decision 2026-10-11).
- [x] Task / Red: `tests/plan_size.rs` failed (three-task validation, fixed prompt, no `--from`, no `read_plan`, no add/remove).
- [x] Task / Green: 1–12 task validation, smallest-split prompt, `plan … [--from plan.md]` with `source-plan.md`, `setup/planning.rs` shared by Generate plan and Read plan (goal from heading), `pick_file` (macOS/Windows), Read plan button, Add/Remove task; old `requires_exactly_three_tasks` updated to the new rule; README, manual, CHANGELOG.
- [ ] Complete: native check with a real plan document and coordinator.

### Slugs, phases, progress, archives and plan rules (R-55–R-59, DD-61–DD-65)

- [x] Plan: R-55–R-59 → BG-21 → SF-45–SF-49 → UC-44–UC-48 → FR-40–FR-44/NFR-19 → QAS-46–QAS-50 → DDR-16 → DD-61–DD-65 (user request 2026-10-11).
- [x] Increment 1 — slug model, tree creation and local exclusion (DD-61): `src/slugs.rs`, `setup/slug.rs`, `create_slug`, slugs preserved by save; `tests/slugs.rs`.
- [x] Increment 2 — progress derivation and tree verifier (DD-63): `src/slug_progress.rs` (stages from file locations; mismatches for duplicates, undeclared files/phases, missing tasks, out-of-order phases); `tests/slug_progress.rs`.
- [ ] Increment 3 — plan rules file and workspace override (DD-65). Core done: `src/plan_rules.rs` (default rules, `~/.agentconductor/plan-rules.md` created once, override precedence), `PlanInputs`, `plan … --rules`; `tests/plan_rules.rs`. Pending: workspace `plan_rules` field, startup passing effective rules, editor (waits for Codex's uncommitted setup/UI work).
- [ ] GitHub #8 — recursively load repository planning rules (enhancement).
  - [x] Plan: extend R-59 / SF-49 / UC-48 / FR-44 / QAS-50 / DD-65 with `<repository>/.agentconductor/plan-rules/**/*.md`; preserve global file and exclusive inline workspace override; keep the default file limit aligned with the current 300-line requirement.
  - [x] Task / Red: add tests for nested/multiple files, lexical ordering, precedence, non-Markdown files, and symlink/outside-root exclusion; targeted test fails until the loader exists.
  - [x] Task / Green: collect local Markdown rules and attach them to the plan coordinator input; existing CLI `--rules <file>` behavior remains unchanged. Scope `.gitignore` exceptions to this subtree so teams can commit shared rules.
  - [x] Verify: plan-rules (5 tests), goal-to-slug planning flow, source-layout, formatting and all-target Clippy pass locally. Full all-target execution hits host sandbox `Operation not permitted` in unrelated cooperative-memory and folder-execution tests; those are not counted as passing.
  - [x] Complete: commit/push the issue branch and open a linked PR for review. Merge and application to the Rust branch remain with the parent task after review.
- [ ] Increment 4 — phased planning, one run per phase, task file movement (DD-62). Core done: `src/phases.rs` (write analysis/plan/phase/task files once, 1–6 phases × 1–12 tasks, safe ids, run plan only for the current phase with earlier-phase dependencies dropped, single-step atomic moves); `tests/phases.rs`. Coordinator phased planning done: `plan … --phases <slug-dir>` asks for analysis + 1–6 phases, validates each phase like a plan with role rules, writes the slug tree and returns phase one as the reviewable plan (`tests/phased_planning.rs`). Run hooks done: `run … --phase <slug-dir> <phase-id>` links the run (`slug-phase.json`); a tested candidate moves the phase to verification and `workflow::merge` (CLI and window) moves it to completed, reporting but not rolling back a failed tree update (`tests/phase_link.rs`). Pending: UI (startup-run passing the link).
- [x] Increment 5 — slug archives in export/import (DD-64): `src/archive.rs` (deterministic store-only ZIP, CRC-32, UTF-8 names, unsafe-entry refusal, staged extraction; validated with system `unzip -t`), `share.rs` export lists `{slug, goal, created_ms, archive, progress}` and import stages/verifies every archive before replacing (backup `.bak`); `tests/archive.rs`, `tests/slug_archives.rs`.
- [ ] Increment 6 — window: slug list, progress, plan rules editor.
  - [x] 6a backend: Generate/Read plan create or reuse the goal's slug and request phases (`--phases`) with the effective rules (`--rules`); a coordinator returning only tasks becomes phase `01-plan`; settle records the proposal's slug phase; Start passes `--phase` to `startup-run`; `next_phase` builds the next phase from the tree without a coordinator; `save_plan_rules` (workspace override / global file, written only when saved); snapshot lists slugs with progress and the current global rules; `Request` moved to `setup/request.rs`. `tests/slug_flow.rs` covers goal → slug → phase 1 → verification → merge → completed → next phase → rules; full regression 294 passed / 12 ignored.
  - [x] 6b page: Slug field (suggested from the goal), Goals & progress card (stages, per-phase counts, mismatch warnings, Plan next phase), Workspace ▾ Plan rules… dialog (global/workspace); `tests/slug_page.rs`; manual §1.4c. Full regression 295 passed / 12 ignored.
  - [ ] Native window check.

### Idle footprint (R-65 / QAS-58 / DD-71)

- [x] Plan: R-65 → NFR-05 → QAS-58 → DDR-06 → DD-71 (user directive 2026-10-11: the product exists to save resources).
- [x] Task / Red: `tests/idle_footprint.rs` failed (1 s `setInterval` in both pages, icons in every snapshot).
- [x] Task / Green: adaptive self-rescheduling refresh (1 s active, 5 s idle, paused while hidden) in workspace and Agent Room; snapshots carry icon data URLs only when `icons: true` (first load / agent kinds change).
- [x] Verify: release build `ui-new`, 30 s idle after 8 s warm-up — before: RSS 105–106 MiB, CPU avg ≈1.8 % with 3–4.5 % spikes; after: CPU avg ≈0.12 % (one 1.4 % sample), RSS 105 MiB right after opening settling to ≈88 MiB. CPU target met; RSS exceeds 100 MiB briefly at window start (WebKit helpers not attributed). Full regression 286 passed / 12 ignored / 0 failed.
- [x] Whole tree (release `ui-new`, 34 s idle): main ≈107 MiB + WebKit GPU/WebContent/Networking helpers ≈85 MiB = ≈192 MiB; average CPU ≈0.49 % across the tree. Quota/discovery children are short-lived and not resident.
- [ ] Follow-up: Agent Room during a run; bring the main process under 100 MiB at window start.

### Empty default agent list (R-66 / QAS-59 / DD-72)

- [x] Plan: R-66 → BG-09 → SF-41 → QAS-59 → DDR-13 → DD-72 (user request 2026-10-11; tests add their agents first).
- [x] Task / Red → Green: `tests/empty_default_agents.rs`; new workspaces have no agents and no coordinator, templates remain in + Add, empty registry saves, planning refused until an agent exists; quota and registry tests now register template agents at start. Full regression 287 passed / 12 ignored / 0 failed.


## Roadmap — messenger integration (R-43, planned)

Not started. Each phase follows Plan → Task → Verify → Complete with TDD.

- [ ] Plan: confirm DD-51 with the user — target company messenger and its API, relay vs. polling, who may approve, default redaction.
- [ ] Phase 1 — notifications: channel port over the audit outbox; Slack (Socket Mode) and generic webhook connectors; per-workspace channel settings and credential-store secrets; QAS-35.
- [ ] Phase 2 — decisions: Allow/Deny for pending tool requests with signature, linked approver, exact binding, expiry and replay checks; QAS-36.
- [ ] Phase 3 — company messenger decisions through the confirmed mechanism; briefing on request.
- [ ] Verify each phase with fixture servers in tests plus a live Slack workspace and the company messenger provided by the user.

### Claude quota collection — DD-66

- [x] Plan: trace R-60 → BG-22 → SF-50 → UC-49 → QAS-51 → DD-66.
- [x] Task / Red: stream conversion, unknown/malformed metadata, live persistence and metadata-only refresh regressions.
- [x] Task / Green: owned-stream collection and native board integration.
- [x] Verify: focused tests (21), source layout, complete local regression (268 passed / 11 ignored), formatting/lint. Windows validation is blocked by GitHub runner billing.
- [x] Complete: manual, changelog, source-linked wiki, agentmemory and commit/push.
- Optimized local macOS build passed. No new release published; actual Enterprise quota emission and Windows runner validation remain unverified.

### Inline agent quota — DD-67

- [x] Plan: R-61 → BG-22 → SF-51 → UC-50 → FR-46/NFR-21 → QAS-52 → DD-67.
- [x] Task: TDD badge behavior and retained-workspace snapshot.
- [x] Verify: 18 focused Rust checks, 1 Python/Node display check and JavaScript syntax; optimized build.
- [x] Complete: docs/wiki/memory, commit/push and replace the previous runtime.

### MCP Jira/Confluence goal imports — DD-68 (active)

- [x] Plan: R-62 → BG-23 → SF-52 → UC-51/52 → FR-47/48, NFR-22 → QAS-53–55 → DD-68.
- [x] Task 1 / TDD: OpenCode-compatible configuration, source bindings, redaction and settings UI.
- [x] Task 2 / TDD: explicit keywords/chips and confirmed shorthand resolution.
- [x] Task 3 / TDD: bounded read-only MCP retrieval and preview/apply with provenance.
- [x] Task 4 / TDD: imported snapshots → goal/slug → phased planning and local wiki provenance index; summaries remain reviewed knowledge-phase output.
- [x] Verify / local: local/remote connector fixtures, missing records, partial results, import safety, native preview/apply and macOS regression.
- [ ] Verify / company: authorized live company server and authentication.
- [ ] Complete: English operator docs, source-linked wiki, agentmemory and reviewed delivery.

### Workspace quota collection regression
Trace: amends R-61 (see docs/README.md, requirement areas).

- [x] Reproduce: active workspace has no last run; display fixtures did not test collection.
- [x] Red: fresh-workspace Codex quota request fails as unknown request.
- [x] Green: independent cache and CLI collection; actual Codex/Claude checks.
- [x] Verify: collection without runs, provider errors, cleanup, refresh scheduling and actual account values; native visual review remains separate.
- [x] Complete: docs/wiki/memory and replaced the prior owned runtime; fresh real account observations confirmed.

### Agent-specific refresh and action icons — DD-69

- [x] Plan: R-63 → BG-22 → SF-53 → UC-53 → FR-49/NFR-23 → QAS-56 → DD-69.
- [x] Task: per-agent two-minute scheduler, accessible refresh icons and Edit/Models/Remove icons.
- [x] Verify: periodic boundary checks, workspace/run cache binding, native CLI collection and cleanup, source layout and Clippy; optimized build checked before runtime replacement.
- [x] Complete: documentation/wiki/memory and runtime replacement; one native app process confirmed.


### Compact quota window presentation — DD-70

- [x] Plan: R-64 → BG-24 → SF-54 → UC-54 → FR-50/NFR-24 → QAS-57 → DD-70.
- [x] Task / Red: single-minimum display and absent plan_type fail new multi-window/Enterprise tests.
- [x] Task / Green: compact quota-controls group, provider duration labels and backward-compatible plan metadata.
- [x] Verify: 282 full Rust checks / 12 ignored before final UI refinement; final focused 14 / 1 ignored, JS display check, live account refresh, async delayed-provider and duplicate-request check, lint/build.
- [x] Complete: wiki/memory and replaced runtime with one-line numeric quota controls.

- [x] DD-70 interaction refinement: enabled button/icon pointer cursors and 5px quota-refresh spacing.


### Stable release numbering and operator screenshots
Trace: amends R-125 (see docs/README.md, requirement areas).

- [x] Plan: current version 0.1.0, subsequent version 0.1.1; GitHub publications are stable releases, not pre-releases.
- [x] Task / TDD: v0.1.0 notes regression fails before section migration; stable publish workflow removes --prerelease.
- [x] Verify: release-note tests, updated English operator manual and actual native screenshots.
- [x] Complete: current changes delivered with preview history preserved.

### Agent preferences and native AC identity — DD-73

- [x] Plan: R-67 → BG-25 → SF-55 → UC-55 → FR-51/NFR-25 → QAS-60 → DD-73.
- [x] Task/TDD Red: missing cadence field and outdated two-minute scheduler fail new checks.
- [x] Task/Green: settings, executable picker, consistent inputs, silent quota and native icon.
- [x] Verify: 293 Rust tests passed / 12 ignored / 0 failed, 22 Python checks, formatting, Clippy, JS syntax, optimized macOS build, actual native UI/screenshots and packaged shared/worktree smoke.
- [x] Complete: English manual/wiki, shared memory, reviewed commits and delivery.
- [x] Platform release follow-up: repository made public; v0.1.1 published with CI-verified macOS and Windows packages (Windows UI verification on a real machine remains open).

### Provider-driven profile and quota reset time — DD-74 / DD-75

- [x] Plan: R-68/R-69 → BG-26 → SF-56/57 → UC-56/57 → FR-52/53/NFR-26 → QAS-61/62 → DD-74/75.
- [x] Task/TDD Red: `tests/provider_switch.rs` (4) and `tests/test_quota_reset.py` failed first.
- [x] Task/Green: `renames` in `save_profiles`, provider onchange with `uniqueId`, dialog order, `quotaBadge` reset suffix in both pages.
- [x] Verify: 299 Rust passed / 0 failed, Python suites, clippy `-D warnings`, fmt, JS syntax.
- [x] Complete: manual, CHANGELOG (v0.1.1), wiki, agentmemory, commit/push.

### Interface language — DD-76

- [x] Plan: R-70 → BG-27 → SF-58 → UC-58 → FR-54/NFR-27 → QAS-63 → DD-76.
- [x] Task/TDD Red: `tests/interface_language.rs` (4) and `tests/test_utf8_sources.py` (2) failed first.
- [x] Task/Green: `language.rs`, `messages.rs`, `i18n.js`, English/Korean JSON catalogs and explicit ID bindings; Settings dialog; textarea placeholders translated, text kept.
- [x] Verify: 303 Rust passed / 0 failed, 26 Python, clippy, fmt; native macOS window in Korean (`docs/assets/workspace-korean.jpg`), saved choice reloaded.
- [x] Complete: manual §1.2c, CHANGELOG, wiki, agentmemory, commit/push.

- [x] 2026-10-13 amendment: app-owned web/native messages use stable IDs and named parameters; locale data is exempt from the code line limit. Catalog coverage and live language-switch checks are in `tests/messages.rs`, `tests/i18n_runtime.cjs` and `tests/test_i18n_catalogs.py`.

### Fallback model list and icon-only Settings — DD-77

- [x] Plan: R-71 → SF-59 → UC-59 → FR-55 → QAS-64 → DD-77; R-70 amendment.
- [x] Task/TDD Red: `tests/fallback_models.rs` (3) failed first.
- [x] Task/Green: `fallbackModels`, poll refresh, help text, ⚙ button, Korean entries.
- [x] Verify: full suites, clippy, fmt.
- [x] Complete: manual, CHANGELOG, commit/push.

### Messenger notifications phase 1 — DD-79

- [x] Plan: R-43 activation → BG-18 → SF-37 → UC-34/UC-61 → FR-28/NFR-17 → QAS-35/QAS-66 → DD-79.
- [x] Task/TDD Red: `tests/messenger.rs` (3 + 1 live) and `tests/messenger_settings.rs` failed first (module absent).
- [x] Task/Green: `src/messenger.rs`, `src/messenger/send.rs`, `workflow::save` and `Startup::settle` hooks, run link before `startup-run`, `messenger`/`save_messenger`/`test_messenger`, Messenger dialog, Korean strings, flush before CLI exit.
- [x] Verify: 310 Rust passed / 0 failed, Python suites, clippy, fmt; live delivery through the system curl to a local HTTPS receiver (Korean text, quotes, JSON content type; refused port reported).
- [x] Complete: manual §1.2d, CHANGELOG v0.1.2, wiki, agentmemory, commit/push.
#### DD-68 implementation acceptance — 2026-10-11

- [x] Plan: activate existing R-62 / BG-23 / SF-52 / UC-51–52 / FR-47–48 / NFR-22 / QAS-53–55 / DD-68.
- [x] Task / Red: missing module/UI, held-open SSE timeout and duplicate local session regressions reproduced.
- [x] Task / Green: workspace settings, on-demand discovery/import, shorthand confirmation, selected source evidence and private wiki index.
- [x] Verify / macOS: local/remote fixtures, child cleanup, stale/tampered evidence, partial failures, native preview/apply, 320 Rust tests and 32 Python tests.
- [x] Verify / Windows: CI 38134378978 passed native tests, all Python contracts, fmt/Clippy and exact packaged shared/worktree execution on source 5cefa6c.
- [x] Complete: English manual/wiki, agentmemory, reviewed commits and verified stable v0.1.2 packages; macOS runtime restarted with the CI binary.
- [ ] Company acceptance: authorized company MCP server and authentication configuration supplied by the operator.


DD-68 UI amendment (2026-10-11): configure MCP connections through the top-bar Settings menu; keep reference insertion and preview beside the goal. The Settings gear uses a 26 px glyph in a 32 × 32 px pointer target.


### Windows quota and icon correction — DD-78

- [x] Plan: R-72 → BG-28 → SF-60 → UC-60 → FR-56/NFR-28 → QAS-65 → DD-78.
- [x] Task / Red: missing fallback badge, launcher precedence and Windows ConPTY timeout reproduced (CI 38131529935); user confirmed error 193.
- [x] Task / Green: extension-aware launcher discovery/query recovery, bounded ConPTY with explicit standard handles, original provider badges.
- [x] Verify / macOS: 320 Rust tests, 32 Python tests, fmt/Clippy and release package smoke (shared/worktree, approval and merge).
- [x] Verify / Windows: CI 38134378978 passed 135 native tests (0 failed, 1 ignored), 32 Python tests, saved npm Codex profile, spaced native/batch Claude quota, trust refusal, icon fixtures and exact packaged execution.
- [ ] Subscription acceptance: user Windows account refresh after installing the corrected build.
- [x] Complete: manual/wiki, agentmemory, reviewed commits and native stable v0.1.2 delivery.


### Custom CLI models without discovery - DD-80

- [x] Plan: R-73 -> BG-29 -> SF-61 -> UC-62 -> FR-57/NFR-29 -> QAS-67 -> DD-80.
- [x] Task / Red: missing manual parser and capability guidance reproduced.
- [x] Task / Green: bounded ID editor, retained IDs, observed JSON compatibility, explicit operator provenance.
- [x] Verify: actual JavaScript parser/UI contracts, durable catalog without a discovery job, translations and native Korean dialog; 320 Rust tests and 32 Python tests passed locally.
- [x] Complete: English manual/wiki, agentmemory, committed changes and updated native runtime; stable release delivery is tracked with the platform checks above.

### Stable v0.1.2 delivery — 2026-10-11

- [x] Plan: preserve v0.1.1 and publish the next stable version without a prerelease flag.
- [x] Task: package exact source 5cefa6ce8a29ee7cdf4f19e302a440be2959d1e6 for macOS Apple silicon and Windows x86_64.
- [x] Verify: [CI 38134378978](https://github.com/neodamul/AgentConductor/actions/runs/38134378978), four jobs passed; macOS 320 Rust tests / Windows 135 Rust tests, 0 failures; 32 Python tests on each platform; fmt and Clippy passed.
- [x] Verify: each packaged binary executed three parallel tasks and three tests in shared and worktree modes; unapproved merge refused and approved merge verified.
- [x] Verify: downloaded archive and binary SHA-256, ZIP integrity, source manifest, dependency notices and SBOM; 42 macOS / 108 Windows dependencies.
- [x] Complete: [stable v0.1.2](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.2), both archives and SHA256SUMS uploaded; current macOS app replaced with the verified CI binary while preserving the workspace and reviewed plan.

External acceptance remains separate: real company MCP authentication and the operator Windows subscription account have not been supplied to CI. The existing macOS accessibility issue after sequential Settings/MCP dialogs remains open; native MCP preview/apply was visually verified, while the custom model dialog exposes its controls in the accessibility tree.

### Messenger decisions phase 2 — DD-81

- [x] Plan: R-43 phase 2 → BG-18 → SF-37 → UC-35/UC-63 → FR-58/NFR-30 → QAS-36/QAS-68 → DD-81.
- [x] Task/TDD Red: `tests/messenger_inbound.rs` (3 + 1 live) failed first (module and dialog fields absent); `messenger_settings` extended for the new secrets.
- [x] Task/Green: `src/messenger/inbound.rs` (codes, parse, RFC 2104 HMAC, Slack/relay readers, `poll_once`, `spawn`), `send::fetch`, named secrets and `status`, `src/ui/setup/messenger.rs`, startup-run hook, dialog fields, Korean strings.
- [x] Verify: 323 Rust passed / 0 failed, Python suites, clippy, fmt; live round trip through the system curl against a local HTTPS stand-in for Slack (announce → history with Bearer token → deny applied → confirmation).
- [x] Complete: manual, CHANGELOG v0.1.3, wiki, agentmemory, commit/push.

### Automatic slug naming — DD-82

- [x] Plan: R-74 → BG-12 → SF-46 → UC-64 → FR-59 → QAS-69 → DD-82.
- [x] Task/TDD Red: `tests/slugs.rs` (romanization, date fallback, truncation) and `tests/slug_page.rs` (no input) failed first.
- [x] Task/Green: Revised Romanization tables in `slugs::suggest_at`, UTC civil date fallback, on-disk collision check in `create_slug`, slug field and script removed.
- [x] Verify: 323 Rust passed / 0 failed, Python suites, clippy, fmt.
- [x] Complete: manual §1.4c, CHANGELOG v0.1.3, wiki, agentmemory, commit/push.
### Settings button spacing amendment — DD-68 / 2026-10-11

- [x] Plan: retain the visible settings gear and menu access while reducing excess title-bar button whitespace.
- [x] Task / Red: native screenshot showed the 44 × 44 px button disproportionately larger than adjacent title-bar actions.
- [x] Task / Green: reduce the button to 32 × 32 px; preserve its 26 px glyph, centered alignment, pointer cursor and focus indication.
- [x] Verify: 4 existing MCP UI contracts passed, optimized build succeeded and native Settings menu opened/closed correctly; screenshot confirms reduced button whitespace.
- [x] Complete: previous owned app stopped, updated runtime reopened with the existing workspace/plan preserved; correction recorded in shared memory.

### Enterprise allocation correction — DD-83

- [x] Plan: R-75 → BG-30 → SF-62 → UC-65 → FR-60/NFR-31 → QAS-70 → DD-83.
- [x] Task / Red: installed Codex protocol budget-only Enterprise response drops individualLimit/credits; regression fails.
- [x] Task / Green: explicit budgets, scope, remaining/allocated and conservative unknown totals.
- [x] Verify / macOS: 323 Rust tests passed, 0 failed, 13 ignored; 32 Python tests passed; fmt/Clippy and optimized build passed. Metadata-only subprocess fixture returns Enterprise allocation 640/1000; native ordinary-account refresh remains functional.
- [ ] Windows Enterprise acceptance: actual Codex/Claude errors and CLI metadata supplied by the operator.
- [ ] Complete: confirmed Codex budget correction is implemented and running locally; both actual Windows Enterprise accounts, Claude Enterprise output and platform CI remain pending.


### Native window behavior correction — DD-84 / v0.1.4

- [x] Plan: R-76 → BG-31 → SF-63 → UC-66 → FR-61/NFR-32 → QAS-71 → DD-84.
- [x] Task / Red: picker is owned by an external script; Windows GUI subsystem and hidden background flags absent.
- [x] Task / Green: main-thread NSOpenPanel, Windows GUI subsystem, console-free background commands and retained CLI parent console.
- [x] Verify / macOS: 328 Rust tests passed, 0 failed, 14 ignored; 32 Python tests; fmt/Clippy and release build passed. Native Browse opens the foreground panel, Cancel preserves fields, selecting the existing repository returns the correct path; saved workspace preserved.
- [x] Verify / Windows: CI 38189018437 passed 143 native tests (0 failed, 1 ignored), including PE GUI subsystem, actual console-free child/pipe fixture, picker owner script and native metadata checks; 32 Python tests, fmt/Clippy passed.
- [x] Verify / packaging: CI 38189018437, all four jobs passed; exact macOS/Windows archives executed shared/worktree parallel workflows, tests, unapproved merge refusal and approved merge; archive/binary SHA-256, source manifest, license notices and SBOM verified.
- [x] Complete: [stable v0.1.4](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.4) published from 0b006b2ac2f1ee4c47a16e37621ca30301b0773f; both native archives and SHA256SUMS uploaded with server digests verified. Previous owned runtime stopped; exact CI macOS binary reopened at /private/tmp/AgentConductor-v0.1.4.app; existing workspace and reviewed plan preserved.
- [ ] Operator acceptance: interactive Windows desktop Browse z-order on the operator machine (CI validates the native owner bootstrap and console behavior).


### New workspace save correction — DD-85

- [x] Plan: R-77 → BG-32 → SF-64 → UC-67 → FR-62/NFR-33 → QAS-72 → DD-85.
- [x] Task / Red: saving a plain directory reproduces git rev-parse not-a-repository; unborn planning fails HEAD.
- [x] Task / Green: validate directory at save; validate baseline before planning artifacts; retain independent quota collection.
- [x] Verify / macOS: 331 Rust tests passed, 0 failed, 14 ignored; 34 Python tests passed, including actual UI cooldown scheduling. Fresh non-Git save/reopen, invalid directory preservation, unborn baseline rejection without artifacts, and quota subprocess without Git/run pass.
- [x] Complete: stable v0.1.5 published; reviewed source 3ce28b0, exact CI macOS runtime reopened, existing workspace/plan preserved; shared memory recorded.
- [x] Product flow: initialization prototype superseded by ordinary folders under DD-88.
- [x] Product correction: ordinary-folder execution is active under DD-88; private history uses Git internally.
- [ ] Reported quota acceptance: operator OS and exact error pending; local current paid-account refresh works.

- [x] Task / Red (quota): paused provider fixture reproduces a shared planning slot and blocked Save.
- [x] Task / Green (quota): separate metadata broker and quota_job ledger; refresh scheduler waits for its slot without skipping the next provider for five minutes.
- [x] Verify (quota): Save succeeds while provider is paused; metadata has no planning job; duplicate refresh is refused; independent fresh-folder subprocess and actual UI scheduling/cooldown tests pass.


### Nonblocking team configuration — DD-86 / v0.1.5

- [x] Plan: R-78 → BG-33 → SF-65 → UC-68 → FR-63/NFR-34 → QAS-73 → DD-86.
- [x] Task / Red: paused model query occupies planning slot; metadata scheduling changes the revision and blocks registration.
- [x] Task / Green: bounded one-worker FIFO, isolated model snapshots, matching-profile catalog application, stable edit revision and immediate guarded registration dialog.
- [x] Verify / targeted: catalog pause/queue/registration/stale-result fixtures and 37 actual JavaScript/Python tests passed; native Models query permits opening/canceling registration and preserves the reviewed plan. Full platform/package verification remains below.
- [x] Complete: exact CI native restart, English manual/README, commits pushed, stable v0.1.5 macOS/Windows binaries and server-verified checksums; shared memory recorded.
- [x] Coordination: agentmemory signal to Claude requesting remote-work registration; Codex retains ownership of metadata/UI/release. Claude confirmed this request meant the connected claude rc session; the registration item is closed.


### Superseded Git initialization prototype — DD-87

- [x] Plan: R-79 → BG-34 → SF-66 → UC-69 → FR-64/NFR-35 → QAS-74 → DD-87.
- [x] Task / Red: initialization request absent; plain-project planning only fails a prerequisite.
- [x] Task / Green: dedicated consent, empty tree/commit, compare-and-set HEAD, untouched index and local audit; separate file-commit consent remains.
- [ ] Verify: false approval, replay, staged/untracked preservation, actual JavaScript continuation and macOS/Windows full regression.
- [x] Closed as superseded: user selected ordinary-folder operation under DD-88. Mandatory initialization and its unreleased UI/API were removed; this prototype is not shipped.


### Ordinary project folders — DD-88 / v0.1.5

- [x] Plan: R-80 -> BG-35 -> SF-67 -> UC-70 -> FR-65/NFR-36 -> QAS-75 -> DD-88.
- [x] Task / Red: folder workflow module absent; existing planning requires Git root/HEAD.
- [x] Task / Green: private bounded folder history, immutable origin fingerprints, plan/run binding, original-change refusal and approved file application.
- [x] Verify / local: real planning subprocess, native startup request, three-worker shared/worktree execution, unapproved refusal, original-edit preservation, exclusions/aliases and modification/deletion backups pass. Full macOS regression: 339 passed, 0 failed, 14 ignored; subsequent five folder tests include the new backup case. 37 Python tests, fmt and Clippy pass.
- [x] Verify / platforms: CI 38199934220 passed macOS 342 tests (14 ignored), Windows 157 (1 ignored), 0 failures; Python 37, fmt/Clippy and four-case Git/folder × shared/worktree smoke passed for each exact package.
- [x] Complete: native interactions, English README/manual and wiki updated, source pushed; stable macOS/Windows v0.1.5 released from 3ce28b08a832c5d1aead4523fb9c04314119ca24; exact CI macOS app running.
- [x] Scope correction: Git initialization is optional. DD-87 is not the mandatory fresh-folder flow; DD-88 supersedes that prerequisite.

DD-86 live verification follow-up (passed): actual native Models refresh invalidated the quota cache because catalog observations were hashed as account identity. Add a failing retained-capacity test; exclude catalog metadata from the quota fingerprint while executable/auth settings remain binding.

DD-88 Windows CI correction: CI 38196650126 passed macOS but Windows folder workflow failed when Git retention ref paths exceeded MAX_PATH. Enable core.longpaths per Git invocation, preserving global user configuration; rerun the same real workflow regression before packaging.

### Claude pre-release review — DD-86 / DD-88

- [x] Plan: QAS-76 resilience amendment to R-78/R-80, preserving NFR-05 resource constraints.
- [x] Task / Red: invalid catalog poisons Snapshot; unstarted replaced copies remain; completed working files remain.
- [x] Task / Green: durable failed metadata observations, continued Save/retry, superseded/orphan pruning, completed working-file compaction with retained Git objects, candidate-stage cleanup and rollback diagnostics.
- [x] Verify / local: restart/retry, queue/registration continuity, evidence/knowledge access after compaction and source layout pass; full Rust regression 342 passed, 0 failed, 14 ignored, plus 37 Python tests and fmt/Clippy.
- [x] Verify / platforms: reviewed-source CI 38199934220 all four jobs passed; 342 macOS and 157 Windows tests, 0 failures; four-case exact package smoke passed on both.
- [x] Complete: reviewed source 3ce28b0, manual/README shipped in archives, stable v0.1.5 published with verified server digests and native restart.

Prior source d9e4a38 passed all four jobs in CI 38197252244, including Windows long-path regression and four-case package smoke. Review hardening requires a new final-source CI before release.

### Stable v0.1.5 delivery evidence

Source: 3ce28b08a832c5d1aead4523fb9c04314119ca24. CI: 38199934220, all four jobs passed. Release: https://github.com/neodamul/AgentConductor/releases/tag/v0.1.5 (draft=false, prerelease=false). macOS archive SHA-256: 9abc807a519704a0a2834a848007c6b021c89004506891f0814b023e0d394d9e. Windows archive SHA-256: beab75cb6c894c52c51a7b3d94509ecbc79bfd075b7af39c46f3ac72f5933003. SBOM includes 42 macOS / 108 Windows dependency records with license texts/notices; no new dependency introduced. Packaged README/manual/license contents match source, allowing Windows CRLF checkout. Exact CI app is running at /private/tmp/AgentConductor-v0.1.5.app; existing health workspace and reviewed plan retained. Native quota shows actual authenticated Claude/Codex results; actual Windows Enterprise operator acceptance remains tracked separately.


### Agent tools guide — DD-89

- [x] Plan: R-81 -> BG-36 -> SF-68 -> UC-71 -> FR-66/NFR-37 -> QAS-77 -> DD-89.
- [x] Task / Red: tests/test_agent_tools_guide.py failed with no guide dialog or button.
- [x] Task / Green: Settings button, static dialog, Korean strings and manual section 1.2e.
- [x] Verify / local: 340 Rust passed, 0 failed, 14 ignored; 41 Python tests, fmt and Clippy pass; English and Korean dialog rendered in headless Chrome with one command per line.
- [ ] Verify / platforms: native app dialog check and macOS/Windows CI after merge.
- [ ] Complete: merge after the v0.1.5 release, changelog entry, shared memory.


### Windows picker path — DD-90

- [x] Plan: R-82 -> BG-37 -> SF-69 -> UC-72 -> FR-67/NFR-38 -> QAS-78 -> DD-90.
- [x] Task / Red: tests/picker_output.rs failed (no parsing function); Windows Korean round trip added to tests/windows_console.rs.
- [x] Task / Green: UTF-8 without BOM in the owner script; BOM-safe picked().
- [ ] Verify: Windows CI round trip and user confirmation on the reporting Windows machine.


### Planning start and activity — DD-91

- [x] Plan: R-83 -> BG-38 -> SF-70 -> UC-73 -> FR-68/NFR-39 -> QAS-79 -> DD-91.
- [x] Task / Red: tests/test_planning_feedback.py and the job.output assertion in tests/planning_progress.rs failed.
- [x] Task / Green: 300 s planning-entry limit, snapshot output activity, waiting/active/stale text, reduced-motion blink.
- [ ] Verify: full regression, macOS/Windows CI and user confirmation on Windows.


### English slugs — DD-92

- [x] Plan: R-84 -> BG-39 -> SF-71 -> UC-74 -> FR-69/NFR-40 -> QAS-80 -> DD-92.
- [x] Task / Red: Codex's tests (tests/slugs.rs, tests/startup_folder_plan.rs with AC_PLAN_SLUG mock) failed on romanization.
- [x] Task / Green: date placeholder for non-English goals, prompt slug, slug.txt, settle rename.
- [ ] Verify: full regression, CI, real coordinator naming on the user's goal.


### Enterprise percentage — DD-93

- [x] Plan: R-85 -> BG-40 -> SF-72 -> UC-75 -> FR-70/NFR-41 -> QAS-81 -> DD-93.
- [x] Task / Red: Codex's tests/test_quota_badge.py expectations for 64%/100% failed.
- [x] Task / Green: percentage amount in both quotaBadge copies.
- [ ] Verify: real Enterprise account; Claude Enterprise usage on Windows still needs the actual /usage output or error to diagnose.


### Windows Claude capacity — DD-94 / v0.1.7

- [x] Plan: R-86 -> BG-41 -> SF-73 -> UC-76 -> FR-71/NFR-42 -> QAS-82 -> DD-94.
- [x] Task / Red: claude_blocker missing; Windows verbatim-folder and first-run fixture cases added.
- [x] Task / Green: git_path working folder, shared claude_blocker on macOS and Windows.
- [ ] Verify: Windows CI, then the user's Windows refresh after completing Claude CLI first-run setup.

- [x] DD-91 amendment: snapshot poll waits up to 300 s while an action is in flight (Red: tests/test_planning_feedback.py::test_snapshot_waits_for_a_running_action).


### Windows workspace corrections / v0.1.8 — DD-95–DD-98
- [x] Plan: R-87–R-90 -> BG-42–BG-45 -> SF-74–SF-77 -> UC-77–UC-80 -> FR-72–FR-75 -> QAS-83–QAS-86 -> DD-95–DD-98.
- [x] Task / Red: C:\ root became C:, delete_workspace was unknown, asynchronous creation helper and corrected MCP labels were absent.
- [x] Task / Green: display-normalized paths, reliable creation, safe archived deletion, generic MCP registration.
- [x] Verify / local: 346 passed, 0 failed, 14 ignored (includes one source-layout check); final focused registry/project/picker/layout tests pass; Python 47, fmt and Clippy pass.
- [x] Verify / native macOS: actual Enter creation, original-workspace return, exact-name/path deletion confirmation, recovery evidence and MCP registration screen verified; existing health goal/reviewed plan preserved.
- [x] Verify / delivery: final source c94bea8; CI 38215024341 passes all four jobs. macOS 348/0/14 and Windows 169/0/1 passed/failed/ignored, plus source-layout checks; Python 48 per platform; four exact-package workflow cases per platform pass.
- [x] Complete: English README/manual/wiki shipped; stable v0.1.8 published with macOS/Windows archives and server-verified SHA256SUMS. Exact CI macOS binary reopened the original workspace; reviewed plan retained.

DD-96 native verification correction: actual Create was refused by historical terminal-success startup records whose PIDs were reused by an unrelated system process (29654, mediaanalysisd). Do not kill that process. Successful reaped startup records no longer gate switching; running/failed/unknown records retain quiescence checks. Add a regression with the current live PID as historical terminal evidence. Keep the creation dialog and title visible until the native command succeeds; report failures inside it and explicitly wire confirmation actions.

### Profile-save correction — DD-99 / v0.1.8 amendment
- [x] Plan: R-91 -> BG-46 -> SF-78 -> UC-81 -> FR-76/NFR-47 -> QAS-87 -> DD-99.
- [x] Task / Red: awaited save helper and visible in-dialog error contract absent.
- [x] Task / Green: await persistence, close on success, retain errors and guard duplicate/busy submissions.
- [x] Verify / local: Python 48 passed; persisted-profile, concurrent metadata registration, source layout and Clippy pass. Native Claude -> Codex fallback saves and closes; cyclic Codex -> Claude policy stays open with inline error. Original health workspace unchanged.
- [x] Verify / platforms: final-source CI 38215024341 and both native packages pass; all delivered assets pin c94bea8.
- [x] Complete: profile save correction ships in stable v0.1.8; superseded e31b010/e71e889 packages were not published.


### Merged Windows quota correction — PR #1 / v0.1.8
- [x] Plan: clarify R-86, UC-76/UC-16 and DD-94/DD-26 for existing quota behavior.
- [x] Task: merge 466169b; preserve project preflight, independent model windows and precise Codex authentication diagnostics.
- [x] Verify / focused: Claude usage and source layout pass; extend actual badge-function fixtures for named windows and prerequisite tooltips.
- [x] Verify / delivery: CI 38215024341 passes validation and packaging on both platforms; actual macOS Claude /usage test passes with zero generation and reaped ownership; native fresh Claude 100%/91% and Codex 48%/49% observed.
- [x] Complete: updated manual/notes included in stable v0.1.8; prior owned QA app stopped, exact CI native app restarted, original health workspace and plan digest 40f0fb859aa7fce1d998fbf24f357928b4789e711b2b77c27012c3d75490cfee preserved. Shared memory handoff recorded.

Delivery evidence: [v0.1.8](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.8), [CI 38215024341](https://github.com/neodamul/AgentConductor/actions/runs/38215024341), source c94bea8b4fb4b2aa37031c3e07089073bd47eaa9. macOS archive SHA256 bad200ddb1ddaf8e73c9ee146c8b34dc6a538644982daa20411d2290c80167c0; Windows archive SHA256 75fc33222f10961e47291a8eaf7118b95c1e509dbbe2701cd351e57508f928db. MIT root license, pinned dependency license texts/notices and SBOM included (42 macOS / 108 Windows components); no new runtime dependency. Live Windows GUI/provider authentication acceptance remains separate from CI and the operator-supplied Windows usage fixture.


### Session communication knowledge asset — DD-08 / DD-29 clarification
- [x] Plan: distinguish CLI interfaces, communication, authoritative state and reviewed knowledge; retain optional agentmemory.
- [x] Task: source observation, maintained wiki/index/log, design clarification and public README explanation.
- [x] Verify: public-docs contract tests 3 passed; UTF-8, local source hashes, README/wiki links and diff checks pass.
- [x] Complete: source-linked knowledge asset and public README documented; shared agentmemory record saved; documentation delivery is separate from pending runtime implementation. v0.1.9 remains owned by the other Claude machine.

The published v0.1.10 predates the selectable adapter; its post-release implementation and acceptance are tracked below.


### Selectable signal transport with Rust fallback — DD-100
- [x] Plan: R-92 -> BG-47 -> SF-79 -> UC-82 -> FR-77/NFR-48 -> QAS-88 -> DD-100; requirements and acceptance criteria recorded.
- [x] Task / Red: tests/signal_transport.rs (default/persisted preference, Local never contacts a healthy server, healthy publish once and idempotent repeat, refused server falls back with cause and the same pollable directive, silent server settles locally within 10 s, briefing route) and tests/test_signal_settings_ui.py failed: no route module or Settings controls. Stale recipient, expiry, restart and duplicate/late acknowledgment were already covered by tests/cooperative.rs and tests/cooperative/memory.rs (exact-ID, idempotent acknowledge); they apply unchanged because the directive identity never changes on fallback.
- [x] Task / Green: cooperative::route (preference file per workspace, record-once signal_route per directive, one external operation per workspace via kernel lease and durable pre-dispatch attempt claim, existing 8 s memory client), checkpoint-issue routing, briefing signal_route, Settings transport/port/last route with Korean strings.
- [x] Verify / local regression: 368 Rust tests passed, 14 external/native-account tests ignored; 51 Python contracts passed; formatting and warning-free Clippy passed. Restart uncertainty and competing-owner regressions pass; original cooperative identity/approval tests remain green.
- [x] Verify / native Settings: isolated macOS workspace selected agentmemory, saved, closed and reopened the dialog; exact preference persisted. QA app stopped and the published v0.1.10 app restored.
- [x] Verify / platforms: [CI 38245260274](https://github.com/neodamul/AgentConductor/actions/runs/38245260274), source 3b0c1f690ca939afe56576de887aae42e16987b5, passed macOS/Windows tests, formatting, Clippy and exact-binary package smoke. Windows logs confirm all eight signal transport tests passed, including restart uncertainty and competing-owner cases.
- [ ] Verify / operator: actual company cooperative CLI recipient, Windows desktop Settings and remote-route absence acceptance.
- [ ] Complete: operator manual/UI documentation, runtime/wiki evidence and reviewed release.

The adapter is implemented on main after v0.1.10. It is not included in that published binary; remaining real-recipient/native acceptance stays unchecked. Review added restart-uncertainty and competing-owner tests; a transport receipt is not an execution acknowledgment.


### Compact app version — DD-101
- [x] Plan: R-93 -> BG-48 -> SF-80 -> UC-83 -> FR-78 -> QAS-89 -> DD-101.
- [x] Task / Red: generated document had no build-version label (zero matching labels).
- [x] Task / Green: both titlebars use a compile-time version placeholder and compact shared styling.
- [x] Verify / local: titlebar version, Room UI and source layout pass.
- [x] Complete: native runtime verification, shared memory and stable v0.1.10 delivery.

### Disposable cache cleanup — DD-102
- [x] Plan: R-94 -> BG-49 -> SF-81 -> UC-84 -> FR-79 -> QAS-90 -> DD-102.
- [x] Task / Red/Green: bounded lifecycle pruning and confirmed Settings cache preview/cleanup.
- [x] Verify: repeated refreshes, active/referenced/unknown protection, aliases, changed previews and platform contracts; native macOS cache preview observed, permanent removal verified with disposable fixtures.
- [x] Complete: manual/wiki, memory and stable v0.1.10 delivery.

### Abandon blocked planning workspace — DD-103
- [x] Plan: R-95 -> BG-50 -> SF-82 -> UC-85 -> FR-80 -> QAS-91 -> DD-103.
- [x] Task / Red/Green: stop-marker planning cancellation and same-window current-workspace deletion.
- [x] Verify: blocked/failed planning, owned quiescence, metadata settlement, refusal retention and project protection; native macOS stop-and-delete completed.
- [x] Complete: manual/wiki, native macOS UI, memory and stable v0.1.10 delivery.

Verification checkpoint (2026-10-12, integrated v0.1.10 source): 360 Rust tests passed, 14 external/native-account tests ignored; 48 Python tests passed; formatting and warning-free Clippy passed. Native macOS observed the version label and read-only cache preview. An independent waiting CLI was stopped through the current-workspace Delete action, its snapshot removed and app data archived, and a fresh workspace opened in the same window; project sources were preserved. At that checkpoint platform CI/release was pending; completed delivery evidence follows. Windows desktop interaction remains operator acceptance.

Delivery: [stable v0.1.10](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.10), source e445e2e221449e88f34a57346ba07025ecf0cabe; [Release CI 38233701284](https://github.com/neodamul/AgentConductor/actions/runs/38233701284) passed both platform validation/package smoke and publication. Downloaded packages passed CRC, binary/archive SHA256, exact source/manual/README, bundled icons, MIT root license, dependency notices/texts and SBOM checks (42 macOS / 108 Windows components). macOS ZIP SHA256 92c35f88b56797cc1138e6c3ff7b0602f8bcded68e99701f880b9c6aaa3b4c02; Windows ZIP SHA256 2ed98ee89a23a9d66bad4209e3d720a8b255c29dfbca74fdf07b85d9b8c1952f. User-authorized removal of 13 Releases strictly below v0.1.8 completed after this audit; all Git tags/history retained. Native Windows desktop interaction remains operator acceptance.

### Signal transport review correction — post-v0.1.10
Trace: amends R-92 (see docs/README.md, requirement areas).
- [x] Plan: review Claude 196e55c against restart/idempotency and bounded-operation requirements.
- [x] Task / Red: simulated dispatch-before-receipt crash republished the directive.
- [x] Task / Green: durable pre-dispatch claim plus kernel-owned workspace lease; no age-based lock stealing.
- [x] Verify: local full regression, isolated native macOS Settings persistence and macOS/Windows CI/package smoke completed.
- [x] Complete: implementation pushed as 3b0c1f6; source-linked wiki and progress evidence updated; shared memory/Claude handoff. Published v0.1.10 tag remains e445e2e; this adapter and correction are source for the subsequent release. Real company recipient acceptance remains separately pending.

### Delivery closure — 2026-10-13 (user decision)

- [x] Complete: v0.1.3 is the delivered binary (macOS aarch64 and Windows x86_64, CI-verified, SHA256SUMS).
- [ ] Follow-up (operator environment): open the Windows package on a real Windows PC.
- [ ] Follow-up (operator account): send a test message through a real Slack or company webhook and answer one tool request from the messenger.

### Agents work inside the workspace sandbox; the coordinator decides beyond it — DD-104
- [x] Plan: R-96 -> BG-51 -> SF-83 -> UC-86 -> FR-81 -> QAS-92 -> DD-104.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Usage query accepts the Claude folder-trust prompt — DD-105
- [x] Plan: R-97 -> BG-52 -> SF-84 -> UC-87 -> FR-82 -> QAS-93 -> DD-105.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Planning start and workspace naming feedback — DD-106
- [x] Plan: R-98 -> BG-53 -> SF-85 -> UC-88 -> FR-83 -> QAS-94 -> DD-106.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Run and task status at a glance — DD-107
- [x] Plan: R-99 -> BG-54 -> SF-86 -> UC-89 -> FR-84 -> QAS-95 -> DD-107.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Goal folders directly in the project folder — DD-108
- [x] Plan: R-100 -> BG-55 -> SF-87 -> UC-90 -> FR-85 -> QAS-96 -> DD-108.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Agent CLI list is a master list — DD-109
- [x] Plan: R-101 -> BG-56 -> SF-88 -> UC-91 -> FR-86 -> QAS-97 -> DD-109.
- [ ] Task / Red/Green: implementation and regression tests.
- [ ] Verify: Windows local tests and native run.
- [ ] Complete: release.
- [x] Verified 2026-11-03 (GitHub #349): implemented in `src/ui/setup/master.rs`; `tests/agent_master_list.rs` added.

### Reorder agent cards — DD-110
- [x] Plan: R-102 -> BG-57 -> SF-89 -> UC-92 -> FR-87 -> QAS-98 -> DD-110.
- [ ] Task / Red/Green: implementation and regression tests.
- [ ] Verify: Windows local tests and native run.
- [ ] Complete: release.
- [x] Verified 2026-11-03 (GitHub #349): implemented in `src/ui/startup.js` (drag and drop, Move up/down); `tests/agent_order_runtime.cjs` added.

### Readable file paths everywhere — DD-111
- [x] Plan: R-103 -> BG-58 -> SF-90 -> UC-93 -> FR-88 -> QAS-99 -> DD-111.
- [ ] Task / Red/Green: implementation and regression tests.
- [ ] Verify: Windows local tests and native run.
- [ ] Complete: release.
- [x] Verified 2026-11-03 (GitHub #349): implemented in `src/ui/i18n.js` and `src/messenger/send.rs`.

### Activity tab reads like the CLI — DD-112
- [x] Plan: R-104 -> BG-59 -> SF-91 -> UC-94 -> FR-89 -> QAS-100 -> DD-112.
- [ ] Task / Red/Green: implementation and regression tests.
- [ ] Verify: Windows local tests and native run.
- [ ] Complete: release.
- [x] Verified 2026-11-03 (GitHub #349): implemented; `tests/room_activity_text.rs`, `tests/room_activity_text.cjs`.

### Coordinator final step in the task list — DD-113
- [x] Plan: R-105 -> BG-60 -> SF-92 -> UC-95 -> FR-90 -> QAS-101 -> DD-113.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Decide a live tool request from its window — DD-114
- [x] Plan: R-106 -> BG-61 -> SF-93 -> UC-96 -> FR-91 -> QAS-102 -> DD-114.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Coordinator decides routine requests and records each decision — DD-115
- [x] Plan: R-107 -> BG-62 -> SF-94 -> UC-97 -> FR-92 -> QAS-103 -> DD-115.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Task list without account usage — DD-116
- [x] Plan: R-108 -> BG-63 -> SF-95 -> UC-98 -> FR-93 -> QAS-104 -> DD-116.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### The coordinator is selectable and shows its work; one name — DD-117
- [x] Plan: R-109 -> BG-64 -> SF-96 -> UC-99 -> FR-94 -> QAS-105 -> DD-117.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Failure cause and the next action on a failed run — DD-118
- [x] Plan: R-110 -> BG-65 -> SF-97 -> UC-100 -> FR-95 -> QAS-106 -> DD-118.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### The next step is always shown — DD-119
- [x] Plan: R-111 -> BG-66 -> SF-98 -> UC-101 -> FR-96 -> QAS-107 -> DD-119.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Plan review and run completion are organised by phase — DD-121
- [x] Plan: R-112 -> BG-67 -> SF-99 -> UC-102 -> FR-97 -> QAS-108 -> DD-121.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### A blocking verification finding fails integration verification — DD-120
- [x] Plan: R-113 -> BG-68 -> SF-100 -> UC-103 -> FR-98 -> QAS-109 -> DD-120.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### The run's phase beside the workspace name — DD-122
- [x] Plan: R-114 -> BG-69 -> SF-101 -> UC-104 -> FR-99 -> QAS-110 -> DD-122.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Readable Agent Room text and agent icons sized to their names — DD-123
- [x] Plan: R-115 -> BG-70 -> SF-102 -> UC-105 -> FR-100 -> QAS-111 -> DD-123.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Task cards in Review the plan fold to one line — DD-124
- [x] Plan: R-116 -> BG-71 -> SF-103 -> UC-106 -> FR-101 -> QAS-112 -> DD-124.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Review the whole phased plan up front — DD-125
- [x] Plan: R-117 -> BG-72 -> SF-104 -> UC-107 -> FR-102 -> QAS-113 -> DD-125.
- [x] Task / Red/Green: implementation and regression tests.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### Operator refinements — 2026-10-13 (R-112, R-116)
- [x] Goals & progress: each phase carries a tag (Completed, Next/In verification, Planned) and the next phase is bold.
- [x] Review the plan heading wraps instead of breaking Korean text into single characters; phase numbers read n/m.
- [x] Fold arrows for tasks and phases are 22 px round controls instead of a small triangle.
- [x] Opening a workspace routes to the work (DD-126, operator request 2026-10-13): an unfinished run opens the Agent Room; a plan ready for review, or planning in progress, scrolls to Review the plan. The startup snapshot carries the last run state.

### A run survives closing or losing the desktop app — DD-127
- [x] Plan: R-118 -> BG-73 -> SF-105 -> UC-108 -> FR-103 -> QAS-114 -> DD-127.
- [ ] Task / Red/Green: implementation and regression tests.
- [ ] Verify: Windows local tests and native run.
- [ ] Complete: release.
- [x] Implemented with GitHub #377: runs are separate processes (own process group, no Job Object shared with the app) and keep working after it ends; closing the window while a run's coordinator holds the run lock asks Keep running (default) / Stop the run and close / Cancel. `tests/close_window.rs`, `tests/close_dialog_runtime.cjs`; on macOS the debug build showed the dialog, Cancel kept the window, and Stop wrote `stop.request` and ended the app.

### Interrupted runs recover and resume automatically — DD-128
- [x] Plan: R-119 -> BG-74 -> SF-106 -> UC-109 -> FR-104 -> QAS-115 -> DD-128.
- [ ] Task / Red/Green: implementation and regression tests.
- [ ] Verify: Windows local tests and native run.
- [ ] Complete: release.
- [x] Verified 2026-11-03 (GitHub #349): implemented in `src/workflow/automatic.rs` and `src/ui/automatic.rs`; `tests/crash_recovery.rs`, `tests/recovery.rs`, `tests/stop_resume.rs`.

### Interruptions and silent workers are visible — DD-129
- [x] Plan: R-120 -> BG-75 -> SF-107 -> UC-110 -> FR-105 -> QAS-116 -> DD-129.
- [x] Task / Red/Green (GitHub #385): `collapseThinking` and `interruptionText` in `src/ui/room.js`; `workflow::interruptions` lists each automatic recovery once with its latest outcome and the run snapshot carries it. `tests/interruption_history.rs`, `tests/thinking_collapse_runtime.cjs`.
- [x] Verify (macOS): suite; Windows: CI.
- [ ] Complete: release.
- [x] Activity: consecutive thinking_tokens events collapse into one line (Thinking… n updates); events carry no time, so the line names their event range instead of "last at hh:mm".
- [x] No-output warning: replaced by R-159 (facts only: last output age and process presence; silence is never called failure).

### Reassign tasks that have not started while the run is working — DD-130
- [x] Plan: R-121 -> BG-76 -> SF-108 -> UC-111 -> FR-106 -> QAS-117 -> DD-130.
- [ ] Task / Red/Green: implementation and regression tests.
- [ ] Verify: Windows local tests and native run.
- [ ] Complete: release.
- [x] Verified 2026-11-03 (GitHub #349): implemented with GitHub #103; `tests/pending_edit.rs`.

### Agents run with the highest permission by default — DD-131
- [x] Plan: R-122 -> BG-77 -> SF-109 -> UC-112 -> FR-107 -> QAS-118 -> DD-131.
- [x] Task / Red/Green: full_access templates, derive_permission, validate_permissions and validate_profiles, Codex full-access resume, read-only coordinator mapping.
- [ ] Verify: Windows local tests and a native run whose verifier opens the UI with Playwright.
- [ ] Complete: release.

### The coordinator resolves verification failures — DD-132
- [x] Plan: R-123 -> BG-78 -> SF-110 -> UC-113 -> FR-108 -> QAS-119 -> DD-132.
- [x] Task / Red/Green: workflow::repair wired after run/resume commands; review_as with the recorded coordinator; tests/repair.rs (Unix fixture).
- [ ] Verify: Windows local tests and the stuck ladder run resumed through Resume.
- [ ] Complete: release.

### Selected-folder execution without project Git metadata — DD-133
- [x] Plan: R-124 -> BG-79 -> SF-111 -> UC-114 -> FR-109 -> QAS-120 -> DD-133.
- [x] Task / Red/Green: external Git binding, recorded baseline, direct cwd, Accept/restore Reject and owned-file warning.
- [x] Verify: focused Windows regressions for external history, baseline restore and edit warnings; existing Git/private mode; installed Codex initial/resume CLI parsing; formatting, Clippy and 62 Python contracts.
- [ ] Native follow-up: Claude rebuild/relaunch and smoke-check direct outputs before removing six legacy snapshots. Ladder phases 1–4 are already completed under the previous flow (Claude signal, 2026-10-13).
- [ ] Complete: release.

### Deleting workspaces needs no replacement name — DD-221
- [x] Plan: R-209 -> BG-164 -> SF-197 -> UC-201 -> FR-203 -> QAS-208 -> DD-221.
- [x] Task / Red/Green: delete_workspace opens the most recently used other workspace; dialog name field removed; tests/workspace_registry.rs deletes until none is left.
- [x] Verify: Windows local tests.
- [ ] Complete: release.

### One goal screen with a single six-step stepper — DD-222
- [x] Plan: R-210 -> BG-165 -> SF-198 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #390; design GitHub #387.
- [x] Task / Red/Green: tests/unified_stepper_runtime.cjs (markup, run marks, availability, navigation); one six-tab nav shared by both screens, src/ui/stepper.js.
- [x] Verify: Node runtime tests, source_layout, i18n contracts, architecture_trace; the UI simulator (tests/ui_sim) showed the Workspace-to-Room round trip.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Left rail with Agents and Phases & tasks tabs — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #392; design GitHub #387.
- [x] Task / Red/Green: tests/rail_tabs_runtime.cjs; src/ui/rail.js moves one tab strip and the agent panel between both rails.
- [x] Verify: every Rust test touching the UI sources and the Node tests pass; the UI simulator showed the cards, tabs and defaults on both screens.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Docked task inspector, closed by default — DD-222
- [x] Plan: Trace: amends R-210 (amends R-165) -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #394; design GitHub #387.
- [x] Task / Red/Green: tests/inspector_fold_runtime.cjs and tests/inspector_fold.rs rewritten first (red), then room.js, room.html, startup.html, CSS.
- [x] Verify: UI Rust tests and Node tests; UI simulator checked the toggle, closed default and decision dot.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Goal list as a right slide-over — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #396; design GitHub #387.
- [x] Task / Red/Green: tests/goal_panel_runtime.cjs, goal_controls_runtime.cjs and slug_page.rs first (red), then the dialog, button and styling.
- [x] Verify: UI Rust tests and Node tests; UI simulator opened the panel from the Workspace and the Room, count and list content checked.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Result popup of a completed goal — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #398; design GitHub #387.
- [x] Task / Red/Green: tests/result_popup_runtime.cjs first (red), then room_result.js, the dialog, the Result button and messages.
- [x] Verify: UI Rust tests and Node tests; UI simulator showed no popup for an already finished run, the popup on the running-to-completed transition and from the Result button.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Task avatars carry the status as a border — DD-222
- [x] Plan: Trace: amends R-210 (amends R-29) -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #400; design GitHub #387.
- [x] Task / Red/Green: tests/room_task_rows.rs rewritten first (red), then room.js and room.css.
- [x] Verify: room_task_rows and the UI tests; UI simulator showed green/red borders, a pulse on running avatars only, 20px avatars and no dots. Chrome rounds the 1.5px border to 1px at 1x scale.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Brand marks for Claude Code and Codex — DD-222
- [x] Plan: Trace: amends R-210 (amends R-34, NFR-12, QAS-27, DD-40) -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #406; design GitHub #387.
- [x] Task / Red/Green: `tests/icons.rs` (bundled bytes and pinned hashes), `tests/release_package.rs` (license text and notice), `tests/room_task_rows.rs` (28px/29px bordered containers) first, then `src/icons/brand.rs`, the package step and the CSS.
- [x] Verify: icon, package, avatar and UI tests; the real app shows the Claude Code and Codex marks in the agent list.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Briefing, chat and Settings as right slide-overs — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #406; design GitHub #387.
- [x] Task / Red/Green: `tests/slide_over_panels.rs` first (red), then the `slide-panel` class on the briefing and Settings dialogs, the chat slide-in and the one-at-a-time rule in `chat.js`.
- [x] Verify: UI Rust and Node tests; UI simulator showed Settings and the briefing as 460px right panels, the chat closing when either opens, and no horizontal scroll.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Design parity check against the approved mock — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #415; design GitHub #387. Every goal-screen issue adds spec entries for the elements it builds.
- [x] Task / Red/Green: `tests/design_parity/` (headless Chrome over CDP, no npm dependency): geometry, computed style and a pixel diff of each element's crop against `docs/design/approved-goal-ui/preview.html`; `tests/design_parity.rs` runs it where Chrome exists. Entries: agent avatar, task avatar.
- [x] Verify: the runner found three real differences (green status border used the accent blue instead of the design's ok green, agent avatar radius 7px instead of 6px, missing avatar fill); after the fixes the task avatar matches pixel for pixel; a mutation (green back to accent) fails the check.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Shell geometry of the goal screen (part 1) — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #408 (checklist items: rail width/padding, rail tabs, step tab row, version size); design GitHub #387.
- [x] Task / Red/Green: design-parity entries `rail`, `rail-tab`, `step-tab`, `app-version`, `titlebar` first (red against the old 290px rail, 33px rail tabs, 51px step tabs and 13px version), then `startup.css` / `room.css`.
- [x] Verify: UI Rust and Node tests; design parity 7 entries pass.
- [x] Part 2: the three step groups have the design's subdued backgrounds (light and dark tokens) and a 14px group icon (parity entries `step-group-*`); the parity runner and its Rust wrapper now run in light and dark.
- [x] Part 3: the step card's header and action footer are sticky so a short window never pushes the actions out of view (parity behaviour check `step-card-fixed-header-footer` at 1280x520, mutation-checked).
- [x] Part 4: the Activity / Changes and tests / Raw logs / Lessons tabs are content-width 29px pills with 7px radius, left aligned (parity entries `view-tab` and `view-tabs-not-stretched`).
- [x] Part 5: the Goal header is compact (17px semibold single line, eyebrow removed; parity entry `goal-title`).
- [x] Part 6: a 32px titlebar button before the Workspace name hides and restores the whole left rail on both screens; the centre takes the space (`rail_toggle.rs`, parity `rail-toggle-button` and the behaviour check `rail-toggle-behaviour`).
- [x] Part 7: step-card action buttons (save, generate plan, approve & run, read plan, write manually, discard) carry a leading 13px icon (`action_icons.js`, `action_icons.rs`).
- [x] Part 8: the rail is 250px and 230px below 900px (Workspace screen and Room; the old 240px/170px breakpoints are gone), checked at 840 and 1280 by parity behaviour checks.
- [x] Part 9: the result summary is one ruled metadata line with 16px/650 values and 14px/500 labels (parity `result-metric-value` / `result-metric-label`).
- [x] Part 10: the titlebar chat, settings and update buttons are 32px with a 6px radius and a transparent border at rest (parity `titlebar-chat`, `titlebar-settings`).
- [ ] Remaining in #408: titlebar item order (discard changes moves to the step footer as in the mock), fixed 36px info row and the Team briefing icon button on the Workspace screen, leading icons on selectors, rail 190px below 600px (full-window reflow is covered by the parity behaviour check `fullscreen-reflow`).
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Goal-list row actions in the webview — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222 (backend: Codex PR for #402). GitHub #402; design GitHub #387.
- [x] Task / Red/Green: `tests/goal_rows_runtime.cjs` (confirmation markup with Cancel as default, same reviewed Goal/folder retried with a fresh revision, errors surfaced, never optimistic), design-parity entries `goal-trash` and `goal-folder` first, then `src/ui/goal_rows.js`, `src/ui/result_view.js` (the result popup shared by the Room and the Goal list), the delete dialog, messages and CSS.
- [x] Verify: UI Rust and Node tests; design parity 9 entries; UI simulator: Result opens the same centered popup over the list, Cancel sends no request, Confirm shows the stopping text, retries and closes only after `deleted`.
- [ ] Real-app check after the backend PRs (#418 ownership fix first, then the Goal action PR) are on main: folder opens in Finder/Explorer, deletion removes only the Goal folder.
- [ ] Complete: release (version 0.2.0 only when the user asks).

### Agent cards and task rows match the design (part 1) — DD-222
- [x] Plan: Trace: amends R-210 -> UC-202 -> FR-204 -> QAS-209 -> DD-222. GitHub #410 (checklist items: agent cards without executable path and capacity text, red removal icon, task rows with chevron and selected edge); design GitHub #387.
- [x] Task / Red/Green: design-parity entries `agent-card`, `agent-tool`, `agent-remove`, `task-row`, `task-status-tag` and `room_task_rows.rs` first, then `startup.js` / `startup.css` / `room.css`; the Room rail now really is 250px (a closed-inspector rule still said 222px).
- [x] Verify: UI Rust and Node tests; design parity 14 entries pass.
- [x] Part 2: blocked/refused tags are red like the avatar border (`blocked_and_refused_task_tags_are_red_like_the_avatar_border`); selecting a task keeps the chosen subview (`selecting_a_task_keeps_the_chosen_subview`); all seven inspector sections already exist.
- [ ] Remaining in #410: status border and attention marker on agent avatars (needs Codex's quota_indicators wiring from #404).
- [ ] Complete: release (version 0.2.0 only when the user asks).

## Bilingual release documentation — DD-134 / v0.1.16

- [x] Plan: pull the latest release source, inspect changed behavior and preserve concurrent Claude work.
- [x] Task / Red: reproduce language-dependent error assertions and missing current screenshot references.
- [x] Task: update both manuals and public README for setup tabs, direct folder execution, recovery, repair and permissions.
- [x] Task / Green: capture genuine English/Korean workspace, profile and completed-run screens; validate linked assets.
- [x] Verify: Rust 393 passed / 0 failed / 14 ignored; Python 63 passed; formatting, Clippy, native checks and package documentation coverage passed.
- [x] Complete: record verified native evidence, prepare the bilingual documentation archive and hand off for the user's v0.1.16 packaging. Commit/push identity is recorded in agentmemory.

### The app updates itself from GitHub releases — DD-135
- [x] Plan: R-126 -> BG-81 -> SF-113 -> UC-116 -> FR-111 -> QAS-122 -> DD-135.
- [x] Task / Red/Green: src/update.rs, src/ui/update.rs, title-bar icon and dialog, menu item, CLI update; tests/update.rs.
- [x] Verify: Windows self-replacement of a running 0.1.15 build with the published v0.1.16 archive; relaunch removes the leftover.
- [ ] Complete: release; macOS bundle replacement verified on a Mac.


### #1203 Report and recover blocked Phase advances

- [x] Plan: extend the retained startup job checks (UC-116, DD-135) to foreground and automatic Phase continuation.
- [x] Red: the update guard accepts a completed startup job using a recycled PID, while the Phase guard refuses it.
- [x] Task: share the guard and confirmed record cleanup, report blocked advancement, and clear stale automatic merge state.
- [x] Verify: 73 local Rust tests, the Plan and Room unblock scenario, and the update and Phase replan browser regressions. Packaged Windows verification remains pending.
- [x] Complete: prepare the 0.2.30 issue-linked change for batched verification.

### #1203 Identify the changes that block a clean planning baseline

- [x] Plan: extend R-42 → BG-13 → SF-36 → UC-33 → QAS-34 → DD-50 with path-level diagnostics.
- [x] Red: planning refused a dirty Git baseline without identifying its files.
- [x] Task: use the same Git status for the baseline dialog and guard. Name dirty paths, including CLI configuration, without changing index or cleanup policy.
- [x] Verify: 16 local Rust tests cover baseline errors, staged and untracked paths, and existing planning and Phase behavior. Clippy passed.
- [x] Complete: prepare the verified issue-linked change for the 0.2.30 batch.

### #1207 Keep untracked CLI runtime config out of the planning baseline

- [x] Plan: R-42 → BG-13 → SF-36 → UC-33 → QAS-34 → DD-50. Integrate the #1170 snapshot directory rule.
- [x] Red: an untracked file in any of the three root CLI directories fails the clean-baseline check.
- [x] Task: filter untracked status only, keep tracked/staged and nested paths protected, and leave runtime files out of baseline commits.
- [x] Verify: 31 local Rust tests, three browser regressions, and Clippy passed.
- [x] Complete: prepare the verified issue-linked change for the 0.2.30.1 hotfix.

### #1187 Retained coordinator records and update preflight

- [x] Plan: R-126 → BG-81 → SF-113 → UC-116 → QAS-122 → DD-135.
- [x] Red: a retained failed terminal job blocks installation when the numeric PID is reused.
- [x] Task: honor recorded exits and add a named, confirmed cleanup action for inconclusive terminal records.
- [x] Verify: 59 local Rust tests and 72 Chromium checks across two widths and both themes. Packaged Windows verification remains pending.
- [x] Complete: prepare the verified changes on the linked issue branch for the 0.2.29 milestone PR.

### #1192 Provider endpoint fallback

- [x] Plan: extend reviewed fallback, endpoint availability and Activity (R-127 → BG-82 → SF-114 → UC-117 → QAS-123 → DD-136; DD-43 and DD-177).
- [x] Red: real subprocess fixtures reporting connection refusal on stderr or stdout fail without using the reviewed fallback.
- [x] Task: detect transport errors, bound CLI retry sequences using profile traits, and show the endpoint reason on automatic handoff.
- [x] Verify: local provider evidence, live retry, custom text and no-fallback scenarios plus bilingual Activity rendering.
- [x] Complete: prepare the change on the linked 0.2.29 branch for batched release validation.

### #1191 Goal deletion contention regression

- [x] Plan: keep the deletion gate held while snapshot succeeds and a competing mutation is refused (DD-36, QAS-18).
- [x] Red: Windows run 47499280894, attempt 1, failed at the two-second receive watchdog before reaching either result assertion.
- [x] Task: retain the explicit gate and use the receive timeout only as a deadlock guard.
- [x] Verify: run the focused gate test and preserve both result assertions. Verify Windows in a batched CI run.

### DD-136 Quota resume coordinator (workflow / TDD)

Persist account availability deadlines and coordinator instructions in the run store. Parse an explicit Claude reset timezone, reflect the local resume time and countdown, and resume due work once under run ownership. For usage restrictions, an available reviewed fallback is eligible immediately, even with a short or unknown reset (#925). Manual reservations and transient-capacity retries retain their own deadlines. Reassignment removes the task reservation; Stop cancels automatic continuation; completed work never restarts. App exit does not own the watcher; reopening restores a missing watcher with an exclusive lease. Unknown zones, incomplete reset windows and profile/model changes never invent a deadline.
Trace: R-127 → BG-82 → SF-114 → UC-117 → FR-112 → QAS-123 → DD-136. Source: user, 2026-10-14.

- [x] Plan: trace requirements, durable coordinator design and cancellation boundaries.
- [x] Red: reset parsing; deadline/fallback boundaries; persistence, reassignment, stop and duplicate watcher tests.
- [x] Task: implement only after recording failing tests.
- [x] Verify: focused Rust39, Python65, formatting, all-targets Clippy; independent native coordinator due execution, lease restart, same-account reassignment and Stop cancellation.
- [x] Complete: own-file commit, main integration/push and AgentMemory handoff.

## v0.1.17 manual and README reconciliation — DD-134 / DD-135 / DD-136

- [x] Plan: compare latest code from b6890f5 with both manuals and the public README; use the requested 0.1.17 documentation version.
- [x] Task: document update controls/checksums/idle gates/private-release limits, persistent availability reservations, five-hour fallback rules, full-diff review and Save-to-Team navigation.
- [x] Task: label existing native screenshots as 0.1.16 reference captures; do not fabricate a 0.1.17 screenshot or claim it is published.
- [x] Verify: all 3 public documentation checks and 19 release/packaging checks passed; README remains 119 lines.
- [x] Complete: verified documentation prepared for commit/push; handoff and resulting commit are recorded in agentmemory.

## Latest-source native screenshot refresh — DD-134

- [x] Plan: preserve the operator's reviewed plan and inspect the current source/package version before replacement.
- [x] Task: build the optimized source with two jobs, terminate the previous owned GUI and recapture four actual native screens.
- [x] Task: execute a fresh exact-binary three-worker fixture, verify overlapping tasks, passing tests and refused unapproved merge before recording the completed run.
- [x] Verify: 3 documentation and 19 package checks passed; screenshot fingerprints recorded; reviewed operator plan unchanged; one optimized GUI restored on its original workspace.
- [x] Complete: refreshed assets and verified runtime prepared for commit/push; resulting commit and handoff recorded in agentmemory.

### Selectable themes and session status tags — DD-137

- [x] Plan: R-128 → BG-83 → SF-115 → UC-118 → FR-113/NFR-49 → QAS-124 → DD-137.
- [x] Task/TDD Red: `tests/interface_theme.rs` (4) failed first; `room_task_rows` and `interface_language` updated to the amended decision.
- [x] Task/Green: 144 color literals replaced by 24 semantic tokens (light E / dark F), named-color and alpha-hex leftovers removed, `ok-bg` split from `accent-soft`, theme preference + `set_theme` + Settings select, session status on its own line, `docs/design-guide.md`.
- [x] Verify: full Rust and Python suites, clippy, fmt; native captures of workspace and Agent Room in light, dark and Korean; token pairs ≥ WCAG AA 4.5:1.
- [x] Complete: CHANGELOG (Unreleased), wiki, agentmemory, commit/push; manual text handed to Codex.

### Plans know whether the project uses Git, and verification commands that cannot work are replaced — DD-138
- [x] Plan: R-129 -> BG-84 -> SF-116 -> UC-119 -> FR-114 -> QAS-125 -> DD-138.
- [x] Task / Red/Green: planner Git line, external Git environment for integration tests, Revision.test_command; tests in tests/folder_workflow.rs.
- [x] Verify: Windows folder_workflow (git diff --check in a plain folder passes; coordinator replaces a failing command).
- [ ] Complete: release.

## Latest GitHub design and build reconciliation — DD-137 / DD-138

- [x] Plan: pull 0211f38, inspect the new design guide and distinguish published v0.1.17 from later source features.
- [x] Task / Red: native dark-theme QA and computed CSS contrast expose an unreadable notification (light contrast 1.21:1).
- [x] Task / Red/Green: disabled primary contrast failed at 1.91:1; existing soft/fill at full opacity now passes in both themes.
- [x] Task / Green: use existing bar/bar-ink and err-bg/err pairs; contrast tests pass for both themes without new tokens or dependencies.
- [x] Task: update README and English/Korean manuals for themes, task-first rows and Git-aware test-command repair.
- [x] Verify: inspect both screens in both themes and Korean; refresh native captures; run design/docs/package checks and confirm the original plan/preferences remain.
- [x] Complete: two verified change units committed/pushed; one optimized app restored on the operator workspace; memory handoff recorded.

## Compact account cards and step explanations — DD-139

- [x] Plan: R-130 → BG-85 → SF-117 → UC-120 → FR-115 → QAS-126 → DD-139.
- [x] Task / Red: exhausted quota test expected percentages only and failed on the appended reset time.
- [x] Task / Green: tooltip-only reset details, compact badge/refresh, reduced card spacing, consistent step introductions and available-width helper text.
- [x] Verify: quota/tabs/theme/docs regression; native light/dark visual checks and updated captures.
- [x] Complete: one updated app, commit/push and agentmemory/Claude handoff.

## Focused Settings and tool guide menu — DD-140

- [x] Plan: R-131 → BG-86 → SF-118 → UC-121 → FR-116 → QAS-127 → DD-140.
- [x] Task / Red: conditional port-visibility runtime test failed before the handler existed.
- [x] Task / Green: readable label/control spacing, conditional port field with retained value, guide moved to workspace menu.
- [x] Verify: Settings/guide regression, both-theme native interaction and document checks.
- [x] Complete: restart one updated app, commit/push and handoff.

### Custom CLIs that approve their own tools can run — DD-141
- [x] Plan: R-132 -> BG-87 -> SF-119 -> UC-122 -> FR-117 -> QAS-128 -> DD-141.
- [x] Task / Red/Green: operator_auto_approve mode, agent form checkbox, tests/self_approving_cli.rs.
- [x] Verify: Windows tests.
- [ ] Complete: release.

## Stable release v0.1.18

- [x] Plan: include DD-137–DD-141 and validated UI changes; next stable version after v0.1.17.
- [x] Task: repair stale planning-progress class selector using the stable review-panel ID; update package version, changelog and bilingual manuals.
- [ ] Verify: full native/platform regressions, package smoke and macOS/Windows CI.
- [ ] Complete: publish both verified binaries and SHA256SUMS; record release/handoff.

## Scrollable release notes — DD-142 (next release)

- [x] Plan: R-133 → BG-88 → SF-120 → UC-123 → FR-118 → QAS-129 → DD-142; preserve v0.1.18 tag.
- [x] Task / Red: actual-body rendering test failed before the panel existed.
- [x] Task / Green: reuse fetched body, literal text binding and focusable bounded-height scrolling.
- [x] Verify: updater status and UI runtime tests, source layout, fmt/clippy.
- [x] CI follow-up: next-source native review test allows 15 seconds for child approval/merge under runner load, preserving all approval assertions and printing the snapshot on timeout.
- [x] Complete: commit/push for the next version; published/tagged v0.1.18 is unchanged.

### DD-143 MCP workflow / TDD

MCP document preview uses the registered workspace coordinator to select the appropriate discovered read tool and schema-valid arguments from enabled server configurations. Server selection, saved configuration and tool results stay linked; changing selection or configuration never displays another server’s stale catalogue. Manual per-tool source bindings are not required in the normal UI. Without a registered/configured coordinator, show registration guidance before launching any document selection. Large Jira/Confluence documents are first preserved as immutable local Markdown with complete source metadata and original hash; the coordinator derives bounded summaries for goal planning while the original remains inspectable. Write/destructive tools, unknown servers/tools and unrelated references are rejected. Follow docs/design-guide.md semantic colors, system fonts, wrapping, and Korean light/dark checks.
Trace: R-134 → BG-89 → SF-121 → UC-124 → FR-119 → QAS-130 → DD-143. Source: user, 2026-10-14.

- [x] Plan: latest main/design guide, requirement trace and read/summary boundaries.
- [x] Red: native oversized response and absent auto-routing API; runtime missing coordinator/server scope cases.
- [x] Implement: server-scoped UI, schema/ID-valid coordinator reads, metadata helpers and full Markdown summaries.
- [x] Verify: native/runtime regressions, Windows portable theme4/language2 and layout checks; actual screenshot capture was unavailable (Computer Use native pipe missing), so no rendered-screen claim.
- [ ] Complete: own-file main integration/push, release verification and Claude signal.


### DD-144 Planning feedback workflow

Retrying plan generation clears the previous visible failure immediately, switches to Review, and shows the selected coordinator CLI icon pulsing with the existing agent-pulse opacity animation. No quota/status color is added. New job IDs control progress, completion and failure; retained logs remain available. CLI cards do not display the paid-fallback shortcut/tag; fallback stays configurable in Edit. Trace: R-135 → BG-90 → SF-122 → UC-125 → FR-120 → QAS-131 → DD-144. Source: user, 2026-10-14.

- [x] Plan / Red: preserve logs and prove the previous failure remains before retry.
- [x] Implement: synchronous reset, job-scoped progress, actual CLI icon, paid-fallback card control removal.
- [x] Verify: runtime job transitions, quota scheduling, translations and semantic-theme checks.
- [ ] Complete: own-file commit/main/push/release and Claude handoff.


### DD-145 Approval and API limit workflow

Plans reverted to their saved values can be approved; actual workspace/plan edits and active jobs still block approval with localized reasons. Compare normalized editable task values against a saved snapshot, retaining null/default semantics and preserving the baseline across local task add/remove. Claude api_error usage_limit_reached / HTTP 429 is an Error even without type/is_error. Persist a quota restriction without inventing utilization or a reset from duration fields; explicit retry/reset timestamps bind the durable reservation and reviewed immediate quota fallback. Show the usage-limit reason instead of an opaque telemetry JSON blob. Trace: R-136 → BG-91 → SF-123 → UC-126 → FR-121 → QAS-132 → DD-145. Source: user, 2026-10-14.

- [x] Plan / Red: untyped API JSON becomes Unknown; unchanged plan remains dirty.
- [x] Implement: explicit restriction cache and normalized review snapshot comparison.
- [x] Verify: real offline CLI-to-durable availability/five-hour fallback, normalized approval guards, native regressions, formatting, Clippy and Python67.
- [ ] Complete: main/push/release and AgentMemory handoff.


### DD-146 / DD-147 Workflow completion

Codex reconnect attempts with a valid n/m counter and explicit WebSocket-to-HTTP fallback announcements are visible Warning events. All raw evidence/session IDs remain; turn.failed, real authentication/quota errors, missing final output, nonzero exit and timeout remain failures. No global Codex config is silently rewritten. The shared workspace menu opens bundled English/Korean user manuals offline with headings, lists, code blocks and safe text nodes; language switches update an open manual. The guide uses model_providers.openai-https (plural) and supports_websockets=false in user-level config. Follow managed Enterprise policy.
Trace: R-137 → BG-92 → SF-124 → UC-127 → FR-122 → QAS-133 → DD-146; R-138 → BG-93 → SF-125 → UC-128 → FR-123 → QAS-134 → DD-147. User, 2026-10-14.
Official setting reference: https://learn.chatgpt.com/docs/config-file/config-reference

- [x] Plan: scoped transient notices and offline shared menu.
- [x] Red: recoverable events rejected, coordinator rejected first reconnect; manual menu absent; quiet review claimed approval lock.
- [x] Implement: narrowly matched warnings, localized safe manual and HTTP guide; read-only review skips availability lease.
- [ ] Verify / Complete: integrated platform tests, main push, stable package and Claude handoff.

### Workspace and Agent Room feedback refinements — DD-148
- [x] Plan: R-139 -> BG-94 -> SF-126 -> UC-129 -> FR-124 -> QAS-135 -> DD-148.
- [x] Task / Red/Green: tests/goal_sources_ui.rs, tests/started_phase_label.rs, tests/room_quota_selection.rs, tests/test_quota_badge.py.
- [x] Verify: Windows Rust/Python/Node UI tests; native screenshot of step 1; tag alignment checked in a browser with the real stylesheets.
- [ ] Complete: release.

### Runs keep going and stay visible — DD-149
- [x] Plan: R-140 -> BG-95 -> SF-127 -> UC-130 -> FR-125 -> QAS-136 -> DD-149.
- [x] Task / Red/Green: tests/transient_capacity.rs, folder_workflow stray test, room_task_rows, busy_button_runtime.cjs + test_busy_buttons.py, room_routing.rs, startup.rs.
- [x] Verify: Windows Rust/Python/Node tests.
- [ ] Complete: release.


### DD-150 / DD-151 Workflow

The planner receives the workspace-selected coordination backend after operator rules, and every worker receives it after its task/dependency/lesson context. Local Rust requires no agentmemory daemon or CLI/MCP tool; progress remains normal owned CLI output captured by Rust. Agentmemory preferred delivery is host-owned and retains local fallback. Optional tool installation guidance cannot require or select a transport. Only registered checkpoint_v1 workers get addressed polling/ack/report instructions and exact executable-path shell examples; no new profile capability, peer recipient or approval is fabricated.

Windows folder/document/executable pickers call IFileOpenDialog directly on the IPC worker STA with the current owner, existing localization and file filters. FOS_PICKFOLDERS selects folders; filesystem/existing-path flags preserve validation. Cancellation returns None and UTF-16 paths retain Hangul, spaces and supplementary characters before common path normalization. No per-click PowerShell process, Forms load or dynamic C# compilation. Selection only fills the field; saving still validates it. macOS picker and deterministic fixture overrides are retained. Actual UI responsiveness must be checked on the target PC; no universal latency bound is claimed.

Trace: R-141 → BG-96 → SF-128 → UC-131 → FR-126 → QAS-137 → DD-150; R-142 → BG-97 → SF-129 → UC-132 → FR-127 → QAS-138 → DD-151. User, 2026-10-14.
Source: https://learn.microsoft.com/en-us/windows/win32/shell/common-file-dialog

- [x] Plan: signal settings govern instructions; replace the per-click Windows helper.
- [x] Red: actual planner/worker prompts lack selected backend, picker starts PowerShell.
- [x] Implement: host-owned routing contract, optional-tool wording and direct COM picker.
- [x] Verify: planner/worker preference regressions, local/remote-failure/idempotence transport checks, Unicode/native console tests, language/theme/docs/layout checks, Python70, fmt and all-target Clippy.
- [x] Complete: own commit/main/push, verified v0.1.21 release and AgentMemory/Claude handoff.


### Workspace transfer menu — DD-152

Use the adjacent localized menu actions Export workspace and Import workspace. The operation remains the existing reviewed workspace configuration/goal archive transfer with local secrets and verification claims handled as before; no raw execution history or extra permission is added by the label change. Native request routing is separated into ui/dispatch.rs to retain the 500-line source bound without changing dispatch semantics.
Trace: R-143 → BG-98 → SF-130 → UC-133 → FR-128 → QAS-139 → DD-152. User, 2026-10-14.

## v0.1.22 documentation and offline HTML — DD-153

- [x] Plan: R-144 → BG-99 → SF-131 → UC-134 → FR-129 → QAS-140 → DD-153; review tagged0.1.21 and new UI workflow.
- [x] Task / Red: HTML rendering regression fails before converter exists.
- [x] Task / Green: semantic generated English/Korean HTML, safe local images/links, lazy native loading and updated operator text.
- [x] Verify: native English/Korean tables, in-dialog locale links and Light/Dark checks; latest screenshots; local Rust448/Python74, fmt/Clippy; both platform CI validations and four packaged workflow modes passed.
- [x] Complete: source19d08999df4b committed/pushed; stable v0.1.22 published; wiki asset and agentmemory/Claude handoff recorded.

Release note: v0.1.21 was published while this documentation update was being verified. Preserve its tag and publish this patch as v0.1.22. Windows release validation previously failed at NO_HEADING; constrain automation to the launched process and retain rendered-control assertions.

Release evidence: [successful Action38549103869](https://github.com/neodamul/AgentConductor/actions/runs/38549103869) and [stable v0.1.22](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.22). Downloaded both published archives; verified archive SHA256SUMS and every internal file hash, source commit and English/Korean semantic HTML contents (platform newlines normalized for text comparison). Formerly failing Windows WebView2 UIAutomation saved the Unicode goal successfully. Existing operator workspace was reopened without running its prepared plan; original Korean/Light preference restored. Physical Windows manual interaction and automatic updater testing remain outside this documentation/release verification; updater testing was previously assigned to Claude.


### v0.1.21 verification and next-version request

Release: https://github.com/neodamul/AgentConductor/releases/tag/v0.1.21; frozen source a0bdb7b3424aff908608c77b579bb4931b0e4340. Native Windows and macOS Rust/Python71/formatting/Clippy validation and exact release-binary packaging passed: https://github.com/neodamul/AgentConductor/actions/runs/38545630595. The tag workflow first timed out finding the Windows UI Automation heading. Its rerun passed that UI test but separate PowerShell containment fixtures timed out. The identical-source main validation and both exact native package smoke jobs fully passed; their unchanged, source/binary/archive-hash-verified artifacts were published to the existing tag. No tests were skipped and no tag or source was rewritten. Both published ZIPs were downloaded and checked against SHA256SUMS and GitHub asset digests.

DD-152: adjacent workspace export/import, localized labels and the unchanged native request routing passed runtime Python and native room-routing/layout/language checks; main integration and v0.1.21 publication completed.

Next version (requested by the user): preserve direct planning-rule editing and allow a selected folder to supply rules by recursively reading its Markdown (.md) files. Keep this separate from the frozen v0.1.21 release. Implement with requirement-to-design trace, design-guide styling, localized message IDs and TDD; show the applied source files and deterministic ordering.


### Saved-project Claude quota retry — DD-154

Saving a project folder after an empty-folder Claude usage attempt immediately schedules a fresh query. Empty project paths are excluded from automatic Claude queries; other providers retain their account refresh schedule. Folder changes invalidate only Claude scheduling context, never grant trust or execution permissions.
Trace: R-145 → BG-100 → SF-132 → UC-135 → FR-130 → QAS-141 → DD-154. User, 2026-10-14.

### Schema-constrained planning replies — DD-155

Planning requests specify an explicit JSON Schema: phases, tasks, owned paths, dependencies and command arguments remain arrays, with registered agent IDs, required fields and no unknown properties. Claude receives --json-schema; Codex receives --output-schema bound to a retained local schema file. Other CLIs receive the exact schema in the planning prompt. Strict phase/task, ownership, role, dependency and human-approval validation remains unchanged; invalid objects are not guessed or silently reordered.
Trace: R-146 → BG-101 → SF-133 → UC-136 → FR-131 → QAS-142 → DD-155. User, 2026-10-14.

- [x] Plan / Red: saved-folder cooldown does not reset; planning invocation has no schema contract.
- [x] Implement: path-aware Claude scheduling and native CLI structured response flags.
- [x] Verify: 16 targeted Rust regressions including the schema-bound phased planner subprocess, Python75 runtime/contracts, source bounds, formatting and all-target Clippy. No authenticated onsite Enterprise account was available; its response is not claimed as verified.
- [x] Complete: own-file commit/main integration/push; local app restart and AgentMemory/Claude handoff recorded in the task completion memory.

CLI references: https://code.claude.com/docs/en/cli-reference ; https://developers.openai.com/codex/cli/reference

## Latest-source manuals and reusable release skill — v0.1.23

- [x] Plan: source b329745; document R-145/DD-154 saved-project Claude quota scheduling and R-146/DD-155 schema-bound planning. Preserve pending planning-folder requirements as unimplemented.
- [x] Task: refresh public README and both Markdown/HTML manuals; add discoverable agentconductor-release skill and portable repository copy using existing packaging scripts.
- [x] Verify: Rust452/Python75, docs/renderer/layout, fmt/Clippy and skill validation passed; native EN/KO new text checked; both platform Release tests and four packaged workflow modes passed.
- [x] Complete: stable v0.1.23 source9f2da2a published; downloaded archive and all internal hashes plus four manual files checked against the frozen tag; skill registered and portable copy committed.

Release evidence: [Action38553599059](https://github.com/neodamul/AgentConductor/actions/runs/38553599059), [stable v0.1.23](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.23). Automatic updater and physical Windows Enterprise metadata were not tested in this documentation release. Native layout was unchanged, so genuine existing screenshots were retained.

## GitHub #4 — DD-156

- [x] Plan: R-147 → BG-102 → SF-134 → UC-137 → FR-132 → QAS-143 → DD-156; completed room vs active execution.
- [x] Red: completed Room creation failed with return-to-workspace message; running report remained attached.
- [x] Green: check actual run/task activity and Controller::busy; detach only after successful transition.
- [x] Verify: completed-room/active-run regression, workspace registry/navigation, room routing, language/source bounds, docs and all-target Clippy passed locally; platform CI pending.
- [x] Complete: issue4 commit0523939 pushed; macOS/Windows validation passed in Action38582625952; GitHub #4 closed with evidence.

## GitHub #5 — DD-157

- [x] Plan: R-148 → BG-103 → SF-135 → UC-138 → FR-133 → QAS-144 → DD-157; reproduce prompt readiness independently of authenticated provider availability.
- [x] Red: native PTY timed out on ❯; actual spent/allocated-only format failed parsing.
- [x] Green: shared prompt/trust readiness, exact allocation subtraction, stage-specific timeouts and no invented date-only timestamp.
- [x] Verify: native PTY trust-choice > prompt → Enterprise allocation fixture, three prompt variants, ownership cleanup, existing usage/budget/time tests, Rust26/Python75 and Clippy passed locally; Windows CI pending.
- [ ] Complete: issue-specific commit/push; onsite Enterprise evidence before claiming the original report resolved.

- [ ] Complete: issue-specific commit/push and GitHub issue result.


### Active workspace navigation — DD-158

Create, open and switch workspaces while planning, metadata collection or execution is active. Keep the owned Startup, child handles, controller and window/run leases for each active workspace; restore that session when revisited and read its current report/logs. Settings and job descriptors already persist in startup.json; progress/evidence remains in the original run, so navigation neither stops workers nor overwrites CLI state. Idle sessions release their leases and reopen from disk as before. Serialize composite navigation, acquire the target first, and retain the original on target/registry failure. Completed parked sessions can release their leases for exact-name-confirmed deletion; active or unknown work remains protected. Ignore late workspace/closed-room responses, reset per-workspace refresh tracking, and request a fresh snapshot before editing the new view. Export/import continues to transfer the existing reviewed configuration archive; live process handles are not exported.
Trace: R-149 → BG-104 → SF-136 → UC-139 → FR-134 → QAS-145 → DD-158. User, 2026-10-15; supersedes the active-navigation restriction in DD-156.

- [x] Plan / Red: actual blocked planner cannot create another workspace; stale workspace/closed-room replies replace the current view.
- [x] Implement: parked active sessions, target-first ownership, serialized navigation, deletion protection and stale-response guards.
- [x] Verify: actual planner progress/completion through workspace creation and repeated switching; same job restoration, running-room reconnection, target lease refusal, active deletion protection and idle lease cleanup; 19 unique targeted Windows Rust tests, Python77 including late-response regressions, source bounds, formatting and all-target Clippy. No macOS/native screenshot acceptance is claimed.
- [x] Complete: own-file main commit/push; local app restart and AgentMemory/Claude handoff recorded in task completion memory.

## v0.1.24 verified native release

- [x] Plan: freeze latest main f9ad6d9, including R-147/DD-156, R-148/DD-157 and R-149/DD-158; preserve existing published tags and pending planning-rule folder design.
- [x] Task: synchronize Cargo version, README and English/Korean Markdown plus generated offline HTML with implemented active workspace navigation and Enterprise quota collection. Existing screenshots show the unchanged layout; no new UI layout is introduced by this release.
- [x] Verify: full locked Rust/Python/formatting/Clippy checks and both native exact-package smoke jobs; download published archives and verify raw archive/internal hashes, tagged source and bilingual manuals.
- [x] Complete: stable v0.1.24 Release Action/publication, separate completion record, main synchronization and AgentMemory/Claude handoff.

Authenticated onsite Enterprise behavior, physical macOS interaction and automatic updater installation are not claimed by fixture or CI validation.

Release evidence: [all five successful Release jobs](https://github.com/neodamul/AgentConductor/actions/runs/38592812353), [stable v0.1.24](https://github.com/neodamul/AgentConductor/releases/tag/v0.1.24), and [downloaded artifact verification](evidence/v0.1.24-release.json). Frozen source aa939ba6fc111bac28331b389fb51199df0e7aab includes the incoming71145c5 deterministic MCP SSE fixture. Both published archives match archive/internal raw SHA256SUMS and GitHub asset digests; README, Cargo.lock, bilingual Markdown/HTML and seven screenshots per platform match the frozen tag. Text comparison alone normalizes platform line endings. Native package receipts verify shared/worktree × Git/folder, three tasks and tests per case, refusal before approval and verified approved integration. No test skip, gate bypass or tag rewrite.

Local Python77, formatting and all-target Clippy passed. Extra local all-target native validation initially exhausted disk space; Codex incremental build cache alone was removed after realpath containment checks. Its retry hit an existing mutual_fallback60s deadline under concurrent subprocess load; failure logs are retained, and the exact-source CI Windows/macOS full suites passed. The full retry finished with284 passed,1 timed-out and1 existing ignored test; the unchanged timed-out assertion then passed alone in33.20s, and the final-source MCP SSE test passed in0.42s. Do not retroactively describe the first full retry as all green. Claude received the verified release handoff; recursive planning-rule folder support remains queued for a later version.
## GitHub #6 — DD-159

- [x] Plan: R-150 → BG-105 → SF-137 → UC-140 → FR-135 → QAS-146 → DD-159; one folder owner, multiple independent goal contexts and preserved execution history.
- [x] Red: real phased fixture run/approval/merge completed; new_goal request was missing.
- [x] Green: new/select goal, optional goal-run links, imported-link clearing, nonterminal/busy protection, project ownership lease and visible native controls.
- [ ] Verify: real completed-run/goal regression, UI runtime, sharing/import compatibility, language/theme/layout and native screenshots.
- [ ] Complete: issue-specific commit/push, platform CI and GitHub resolution; patch release through the registered skill.

## Rust-only application and build migration — DD-160

- [x] Plan: R-151 → BG-106 → SF-138 → UC-141 → FR-136 → QAS-147 → DD-160; keep installed UI/runtime, release packaging, manual generation and owned verification in Rust; preserve external CLI integration.
- [x] Task 1: inventory the runtime and release path; select the Rust binary as the offline manual-render command without adding a server or dependency.
- [x] Red / Green: Rust tests first failed without a renderer; implemented safe Markdown tables, links, code blocks and offline PNG assets in `src/manual.rs`.
- [x] Verify Task 1: generated English/Korean HTML matches committed files exactly; sanitizer tests, source-layout check and all-target Clippy pass.
- [x] Task 1 cleanup: removed the superseded Python manual renderer and its three Python-only tests; Rust tests retain generation, escaping, local-image and escaped-table-pipe coverage.
- [x] Verify Task 1 cleanup: focused Rust renderer tests, source layout, formatting and all-target Clippy pass; the three legacy renderer contracts passed before removal.
- [x] Task 3 / release notes: Rust unit tests cover exact extraction, missing/empty sections, UTF-8 and the release workflow; removed `scripts/release_notes.py` and its Python test.
- [x] Verify release notes: CLI output matches the former script byte-for-byte for v0.1.24; focused tests, formatting and Clippy pass.
- [x] Task 3: moved macOS Finder bundle assembly to Rust, preserving the executable/icon layout, plist metadata, executable mode and overwrite protection; removed `scripts/macos_bundle.py`.
- [x] Task 3: moved ZIP archive creation to Rust; retain relative package paths, DEFLATE compression, executable metadata, DOS date bounds, symlink rejection and partial-file cleanup; removed `scripts/release_archive.py`.
- [x] Verify Task 3 locally: macOS bundle and archive tests, full Rust suite, remaining Python contracts, formatting, Clippy and license-text review for both native target dependency sets pass.
- [x] Task 3: moved packaged-binary manifest, SHA-256 and checksum-file validation to Rust before execution; removed the Python validator and its duplicate tests.
- [x] Verify package preflight locally: tests cover valid packages, corrupt hashes, unsafe names, malformed commits, checksum mismatches, symlinks and the hidden CLI response.
- [x] Task 3: moved packaged-workflow acceptance into the Rust CLI; verify shared/worktree execution on Git repositories and plain folders, parallel scoped tasks, tests, diffs and the approval-gated merge; removed the Python smoke runner.
- [x] Verify Rust smoke migration locally: red-before-command and green integration test; all Rust targets (478 passed, 14 ignored), release-mode smoke suite (6 passed), Python contracts (66 passed), formatting and Clippy pass.
- [x] Fix Windows ZIP timestamp fixture: CI on 90df88e showed epoch setup was Unix-only while the 1980 clamp assertion ran on every OS; set and verify epoch before archive creation on all platforms.
- [x] Verify ZIP archive fixture locally: all 3 archive integration tests pass on macOS.
- [x] Verify ZIP timestamp fixture on exact-source Windows CI: `Execute applicable native tests` passed on commit a4a5fe0 (run 38730449653); the full Windows job later failed Clippy on the Unix-only permissions binding, with package jobs skipped.
- [ ] Verify this acceptance path in exact-source macOS and Windows package CI.
- [ ] Verify Task 3: validate generated plist and Rust archive command in exact-source macOS and Windows package CI.
### Task 3.1 — Native package assembly in Rust

- [x] Plan: preserve exact target binary and source commit, dependency closure, SPDX allowlist, reviewed upstream license provenance/digests, bundled SQLite notice, referenced README assets, macOS bundle, SBOM, license notices and checksums; refuse overwrite and validate before output.
- [x] Red: Rust package contract tests first failed with the unimplemented assembler; coverage now includes both targets, upstream revision/version/digest, SQLite notice, unsupported licenses, missing files and staging cleanup.
- [x] Green: implemented the Rust package/license modules and `package-release` CLI; the native-package CI step now invokes the Rust binary without adding dependencies.
- [x] Verify core contracts: 6 Rust package tests; full Rust suite 484 passed / 14 ignored across 163 suites; all-target Clippy and formatting pass locally; authored Rust source/test files remain below 500 lines.
- [x] Complete source migration: remove the three Python release packagers and duplicate Python package test; update the registered release skill, platform workflow, and LLM wiki.
- [x] Fix Windows Clippy regression: cfg(unix) permission metadata now uses a shadow binding; macOS Clippy passes locally.
- [x] Verify the actual native package-release command on macOS commit 46c0e4e: exact commit and binary hashes, 58 dependency notices, ZIP checksum/CRC, and all four smoke modes (Git/folder × shared/worktree), including tests, diff review, approval refusal and approved merge.
- [x] Verify exact-source macOS/Windows validation and package artifacts in GitHub CI: run 38733217698 passed all four jobs (native validation and exact-package smoke on macOS and Windows) for commit 46c0e4e; downloaded ZIPs verify with `ARCHIVE-SHA256SUMS` (macOS `f562ef5e6ae7be8aee62284300f65c7ef1c26bfe39dcd4db73cc8db63cda0d20`, Windows `e3a6b964c3de6d9b10a15526ca069de7c08f384cbec737e8d77c26beef68de3b`).
- [x] Complete: both native runners built the clean-commit binary, rendered bilingual manuals, ran package-release and approval-gated workflow smoke, and retained package/evidence artifacts.

- [ ] Task 2: measure idle resources; port the JavaScript-driven desktop UI to Rust while preserving keyboard/accessibility, bilingual behavior and cross-platform screens.
- [x] Task 2.1 / TDD: move Jira issue-key and labeled Confluence page-reference suggestion parsing and explicit-reference span extraction from JavaScript to a bounded Rust parser exposed through the existing native request channel; add integration and UI runtime regression coverage.
- [x] Verify Task 2.1: final UTF-16 span-based UI passes the complete offline Rust all-target suite, 59 Python contract tests, MCP UI runtime, source-layout limit, formatting and all-target Clippy; 14 environment-dependent Rust tests remain ignored.
- [ ] Task 2 remaining: migrate the rest of the interactive UI behavior and remove project-owned JavaScript runtime logic while preserving one-window, low-resource native desktop behavior.
- [x] Task 2.2 / TDD: replaced duplicate JavaScript quota badge formatters with Rust-localized snapshot data for startup agent cards; retained compact Enterprise percentages, window sorting, reset details, and stale/unavailable output.
- [x] Verify Task 2.2: all-target Rust regression (499 passed, 14 ignored), all 44 Python contracts, focused Clippy, formatting and diff checks pass; the slow repository-wide source-layout test was filtered after blocking, and changed Rust files were checked directly for the 500-line/test-separation rules.
- [x] Task 2.3 / Plan: move per-agent quota refresh interval decisions into Rust snapshots, retaining the current 1–60 minute setting (5-minute fallback), async metadata queue, and immediate retry when Claude's project binding changes.
- [x] Task 2.3 / Red: Rust boundary tests first failed because the native refresh policy was absent; startup snapshot tests and source-contract tests cover both consumers.
- [x] Task 2.3 / Green: added one Rust interval policy and per-profile snapshot map for startup and Agent Room; removed the duplicate JavaScript due predicates.
- [x] Task 2.3 / Verify: Rust all-target regression (502 passed, 14 ignored, 1 slow source-layout test filtered), all 44 Python contracts, quota scheduling/project-change contracts, formatting, all-target Clippy and diff checks pass; cooldown advances only after an accepted startup refresh, and rejected refreshes remain retryable.
- [x] Task 2.4 / Plan: move quota window labels from Agent Room JavaScript into the existing Rust quota display layer and pass localized labels through the native snapshot; preserve provider order and bilingual text.
- [x] Task 2.4 / Red/Green: Rust tests first failed because the room label map was absent; added it to snapshots and removed the duplicate/unused JavaScript formatters.
- [x] Task 2.4 / Verify locally: Rust all-target regression 505 passed, 14 ignored, 1 slow source-layout scan filtered; all 43 Python contracts, focused native-room/quota tests, formatting, Clippy, diff and changed-file line-limit checks pass.
- [x] Task 2.4 / Platform CI diagnosis: exact-source Windows CI passed on `b5a5cd0`; macOS CI exposed a parallel test-fixture collision in `tests/macos_bundle.rs` (timestamp-only temporary directory names).
- [x] Task 2.4 / TDD correction: replace timestamp-only fixture naming with collision-safe process/counter IDs and add a distinct-directory regression; focused macOS bundle tests pass locally (3 passed).
- [x] Task 2.4 / Verify platform CI: run 38756510671 passed macOS and Windows validation; Windows native package smoke passed. Its queued macOS package job was superseded by the next source push.
- [ ] Task 2.4 / Native interaction/accessibility: gather platform evidence; non-quota restriction/availability date formatting remains JavaScript until its Rust UI port.
- [x] Task 2.5 / Plan: move Enterprise budget-row labels and percentage/amount selection into Rust quota snapshots; preserve stale, unlimited, bilingual, and reset data behavior.
- [x] Task 2.5 / Red/Green: added Rust tests before the snapshot API existed; implemented shared remaining/allocated percentage logic, per-agent row data, and removed the duplicate JavaScript calculations.
- [x] Task 2.5 / Verify locally: quota display tests (7), native room snapshot test (1), formatting, all-target Clippy, diff check, and changed Rust file limits pass.
- [x] Task 2.5 / Verify platform: the corrected Rust snapshot contract and budget UI passed exact-source macOS/Windows validation and both native-package smoke jobs in run 38763436037. Native display/accessibility evidence remains open under Task 2.4.
- [x] Task 2.6 / Plan: move Agent Room quota window and Enterprise budget reset-time formatting to Rust snapshots; preserve local timezone and English/Korean reset labels, and keep missing resets hidden.
- [x] Task 2.6 / Red/Green: add reset-label/localization/null and UI snapshot contract coverage first; the new test failed before `window_reset_labels` existed, then passed after Rust snapshot formatting replaced JavaScript `Date` formatting for quota rows.
- [x] Task 2.6 / Verify locally: quota display and native-room suites pass (9 tests); all-target Clippy, formatting and diff checks pass; changed code/test files remain below 500 lines.
- [x] Task 2.6 / Repair stale cross-platform assertion: replace the obsolete JavaScript-share test contract with the Rust snapshot contract; the quota display, room quota selection, and native-room suites pass (11 tests).
- [x] Task 2.6 / Verify platform: exact-source macOS/Windows validation and both package/execute smoke jobs passed in run 38763436037 for `0faefc1`; Rust-generated English/Korean manuals and exact release binaries were exercised.
- [ ] Task 2.6 / Native display/accessibility: inspect both platform UIs, reset labels, screen-reader names, keyboard navigation and Korean IME behavior.
- [x] Task 2.7 / Plan: add DD-161 native Rust UI prototype gate; evaluate minimal eframe/egui (MIT OR Apache-2.0, AccessKit) against existing Wry resource budget, keyboard, bilingual, accessibility, and platform requirements before migrating production screens. No dependency added before prototype evidence.
- [x] Task 2.7 / Prototype TDD: build an isolated eframe 0.37.0 native window with English/Korean text, a goal input, and agent-state controls; an AccessKit-tree test first exposed the missing goal-field name, then passed after adding an explicit accessible name.
- [x] Task 2.7 / macOS build: offline release build and accessibility test pass; removing bundled default fonts avoids their OFL/Ubuntu font license expression, and the system-font build is 7.7 MiB with 290 normal dependency-tree entries.
- [x] Task 2.7 / macOS idle resources: after 65 seconds, `footprint` reported 47 MB physical footprint and `ps` reported 0.0% CPU; launch peak was 156 MB. Follow NFR-05 and the existing WebKit baseline by comparing physical footprint, not RSS (shared framework pages inflate RSS).
- [x] Task 2.7 / macOS interaction: packaged native window exposed the named goal text field and checkbox in AccessKit; Tab moved focus to the checkbox, Space toggled it, and Korean text rendered in the goal field.
- [x] Task 2.7 / License TDD: package-provenance test first failed on unreviewed BSL-1.0; pin exact upstream BSL-1.0 and ISC texts by source commit and SHA-256, allow these permissive SPDX licenses, and verify both notices are assembled into the Windows package. License tests pass; this does not add eframe to production.
- [x] Task 2.7 / Repository probe TDD: promote the isolated AccessKit and `Room::dispatch` tests into an opt-in `native-ui-probe` feature and separate binary. The first build failed on the absent probe module, then exposed the eframe 0.37 `App::ui` API and test texture cleanup contract; after fixing those, both accessibility and direct-dispatch tests pass. Default app/package targets do not enable eframe.
- [x] Task 2.7 / macOS candidate CI: exact-source run 38777444017 for 64446d4 passed native tests, optional probe tests/build/Clippy, package and embedded-UI checks, formatting, and lint.
- [x] Task 2.7 / Windows candidate CI: exact-source run 38777444017 passed the native build, source layout, full native tests, optional probe tests/build/Clippy, package contracts, formatting and lint. No release dependency is enabled.
- [x] Task 2.7 / TDD fix for optional binary selection: exact package step failed on macOS because Cargo could not choose between the production CLI and the feature-gated probe (`cargo run --release --locked -- manual render`). Setting `default-run = "agentconductor"` made the same offline release command render both manuals successfully.
- [x] Task 2.7 / Verify fixed package workflow: exact-source run 38780554955 on 7a1b12f passed macOS and Windows validation, optional native UI tests/build/Clippy, Rust manual rendering, optimized release build, and execution of each platform's exact packaged binary. This verifies the default package excludes the optional eframe probe.
- [x] Task 2.7 / Current-main confirmation: run 38784456587 on 1639d1c also passed macOS and Windows validation and packaged-binary smoke checks; the candidate's source and release packaging are still limited to the Rust CLI with WebView-based UI.
- [x] Task 2.8 / Goal-save exact-source verification: run 38788589621 on `ed273bf` passed macOS and Windows native tests, optional eframe probe tests/build/Clippy, source-layout and packaging contracts, formatting, all-target Clippy, Rust manual generation, and both release-package execution smoke checks.
- [ ] Task 2.7 / Remaining gates: physical Korean IME composition is untested and the skeletal prototype does not yet meet the product's visual/responsive layout; candidate-package license/resource comparison remains unverified. The workflow's current default-app package jobs do not contain eframe.
- [ ] Task 2.7 / Decision: accept eframe only if every DD-161 gate passes; otherwise evaluate another native Rust UI implementation without keeping JavaScript/WebView as the final UI.
- [x] Task 2.8 / Integration architecture: inspected the production entry points and verified `Room::dispatch` is the Rust request boundary for workspace and Agent Room operations. A native shell can reuse `Room`, `Startup`, `Controller`, approval checks and leases directly, without adding a local server or retaining WebView IPC.
- [x] Task 2.8 / Dispatch TDD proof (isolated prototype only): the direct-dispatch snapshot test failed before `RequestWorker` existed, then passed with a bounded request channel and background `Room::dispatch` worker. This proves the narrow request/result path; it is not production integration or screen parity.
- [x] Task 2.8 / Snapshot-render TDD: added a regression test that saves a goal through `Room::dispatch`, requests the Rust snapshot, and verifies the native renderer paints that saved goal; removed the static Claude/Codex preview cards and renders registered profiles from snapshot data. Opt-in probe suite: 3 passed; Clippy with warnings denied and formatting pass. This remains a prototype renderer, not production-screen parity.
- [x] Task 2.8 / Goal-save TDD: the AccessKit contract failed before the accessible Save goal action existed; added a revision-bound request that preserves the rest of the config, sends save through the bounded background worker, then fetches a fresh snapshot only after `{ "saved": true }`. The probe keeps controls disabled while saving and shows errors. The async round-trip test verifies the persisted goal; probe suite 4 passed, Clippy and formatting pass. Production integration remains pending.
- [x] Task 2.8 / Workspace identity TDD: extended the opt-in native probe's form to edit workspace name and goal together; accessible field/action contracts and the `Room::dispatch` save-refresh round trip verify both values persist. Focused probe suite 4 passed. This is still an isolated prototype slice and does not replace the shipped WebView UI.
- [x] Task 2.8 / Repository path TDD: added the repository path field to the opt-in native workspace form and verified persistence through the async Rust dispatch path. The test asserts the canonicalized macOS path; focused probe suite 4 passed and focused Clippy is clean. This remains an opt-in prototype slice.
- [x] Task 2.8 / Native folder-picker TDD: added an accessible Browse control that opens the existing platform picker on the background worker; selection fills the repository field and cancellation preserves its prior value. Worker response and cancellation-state tests pass; focused suite 6 passed, targeted Clippy is clean, and both code/test files remain under 500 lines. The screen is still an opt-in probe, not the shipped UI.
- [x] Task 2.8 / Workspace isolation TDD: the new save contract first failed to compile because the selected isolation mode was not part of the request; added Shared folder and Git worktree radio controls, snapshot restoration and mode persistence through the existing Rust save handler. The accessible native probe suite passes all 7 tests and focused Clippy is clean; this remains an opt-in probe, not shipped UI parity.
- [x] Task 2.8 / Workspace isolation exact-source verification: run 38804235226 on `8683862` passed native validation and exact release-package execution on macOS and Windows, including the updated native probe tests. The implementation is still probe-only; production UI migration remains open.
- [x] Task 2.8 / Exact-source verification: run 38799761260 on `ec1339c` passed macOS and Windows native validation, optional probe tests/build/Clippy, repository contracts, formatting, all-target Clippy, Rust manual rendering, and both exact release-package smoke checks. The native workspace controls remain in an opt-in probe; production UI parity and migration are open.
- [ ] Task 2.8 / TDD: build the bounded native request/result handoff and state rendering; keep child-process/filesystem waits off the UI frame thread, and preserve Workspace plus Agent Room as separate windows/viewports. Add interaction and workflow parity tests before replacing either existing surface.
- [x] Task 2.9 / Plan: expose registered profile templates and coordinator selection in the native Workspace team step; preserve Rust-owned profile validation, private environment carry-over and the 16-profile limit. Verify unique IDs and profile/coordinator persistence through the existing save dispatcher before treating the native screen as editable.
- [x] Task 2.9 / Red/Green: added template ID-collision/capacity and coordinator persistence regressions first; compile failed while the profile helper and request fields were missing. Added template-based agent registration, a unique suffixed ID, the 16-profile cap, coordinator radio controls, and save/restore via the existing Rust dispatcher.
- [x] Task 2.9 / Verify: native probe suite 9 passed, including a real Room::dispatch save/snapshot round trip for Claude/Codex profiles and Codex coordinator; focused feature Clippy, rustfmt and diff checks pass. src/native_ui_probe.rs (439 lines) and tests/native_ui_probe.rs (302 lines) remain under 500 lines. Production UI migration is still open.
- [x] Task 2.9 / Cross-platform verify: exact-source run 38808098099 passed after a failed-job-only retry. macOS and Windows validation, native UI probe, formatting/Clippy, bilingual manual rendering, and both exact release-package smoke jobs passed; the first Windows UI Automation `NO_HEADING` did not reproduce.
- [x] Task 2.10 / Resource: remove the full workspace snapshot clone from every native UI frame by borrowing disjoint team state fields; preserve existing Team behavior and pending-state controls.
- [x] Task 2.10 / Verify: the existing native probe regressions (9 passed), feature Clippy and workspace `cargo fmt --check` pass; `src/native_ui_probe.rs` is 439 lines and its test remains 302 lines. Exact-source run 38812385807 passed macOS and Windows validation plus bilingual manual and exact release-package smoke jobs.
- [x] Task 2.11 / Plan → Red → Green: add a Rust-native Agent Room snapshot renderer for the run goal, run state, and each task's assigned agent/status; the regression first failed because only the workspace goal was rendered. Active tasks pulse green, approval/blocked states are amber, failures red, completed green, and pending/unknown gray. The view requests a 500 ms repaint only while work is running.
- [x] Task 2.11 / Verify locally: 11 native UI regressions pass, focused feature Clippy and rustfmt pass; `src/native_ui_probe.rs`, its Rust renderer module and the integration test are 434, 69 and 54 lines. The 500 ms blink test exposed that a continuous sine pulse could repeat the same color at repaint boundaries; use alternating half-second phases instead. This rendering slice remains in the opt-in prototype; actual production-window integration, cross-platform UI acceptance and exact-source CI remain open.
- [x] User workflow directive: keep normal push/PR CI triggers; verify each implementation unit locally and continue without waiting for hosted CI, which may run independently. Release still runs the reusable macOS/Windows validation.
- [x] Task 2.12 / Plan: render the actual `Controller::snapshot` envelope in the native Agent Room probe while retaining the startup/proposal snapshot and existing prototype fixtures; preserve the existing Rust snapshot schema.
- [x] Task 2.12 / Red: a regression using the real `report.state`, `report.plan` and `report.tasks` shape failed because the renderer only read top-level fields.
- [x] Task 2.12 / Green: read the nested report when present, with fallbacks for startup `run_state`, workspace proposal plan and existing top-level probe snapshots.
- [x] Task 2.12 / Verify locally: 12 native UI tests, all-target compile, source-layout (500-line/test separation), feature Clippy, rustfmt and diff checks pass. Graphify extraction of the touched renderer/test produced 10 nodes and 13 edges. CocoIndex is unavailable as a CLI or enabled tool here; no dependency was added.
- [x] Task 2.12 / Complete: the bounded renderer slice is complete, but production Agent Room connection, screen/workflow parity and native platform acceptance remain open.
- [x] Task 2.13 / Plan: add a probe-only launch path that opens a real run through `Room::open`, shows the real controller snapshot in an Agent Room surface, and keeps the existing workspace probe path intact. Do not launch WebView or construct a second Room/controller; retain standard Room recovery behavior.
- [x] Task 2.13 / Red: the real-run/accessibility regression did not compile because the probe had no Agent Room connection constructor.
- [x] Task 2.13 / Green: add `--room <run-dir>` to the existing opt-in probe binary; construct through `Room::open`, render only Room controls, and refresh snapshots asynchronously on the existing bounded worker. Active jobs refresh every second and idle runs every five seconds, matching the shipped Room cadence.
- [x] Task 2.13 / Verify locally: 15 native UI tests, native probe binary check, default all-target compile, source-layout (500-line/test separation), feature Clippy, rustfmt and diff checks pass. Touched source/test files remain under 500 lines.
- [x] Task 2.13 / Complete: the actual run controller is now reachable in the opt-in native probe without starting WebView or constructing another Room/controller. `Room::open` retains its standard recovery/auto-resume policy. Production UI replacement, full workflow/accessibility parity, native macOS/Windows UI acceptance and resource measurement remain open.
- [x] Task 2.14 / Plan: expose a confirmed, reasoned stop action in the native Agent Room probe using the existing `Controller::action`/`workflow::stop` boundary; preserve busy-state disabling and audit semantics.
- [x] Task 2.14 / Red: accessible stop/confirmation and revision-bound stop-request regressions failed because the native Room had no stop controls or request builder.
- [x] Task 2.14 / Green: show Stop only for stoppable states; require confirmation and a nonempty reason; send the revision-bound request through the existing worker; preserve the accepted message and refresh the controller snapshot.
- [x] Task 2.14 / Verify locally: the real SQLite-backed fixture transitions from `waiting_availability` to `stopped`; stop controls and reason field are accessible, terminal runs hide/clear a stale confirmation, and empty or >16 KiB reasons are rejected. All 17 native UI tests, default all-target compile, source-layout, focused feature Clippy, rustfmt and diff checks pass. All modified Rust source/test files are ≤500 lines (`native_ui_probe.rs` is exactly 500).
- [x] Task 2.14 / Complete: the stop interaction is implemented in the probe. Existing coordinator stop processing remains authoritative; an accepted request is not described as an instantaneous process kill. Production UI replacement, other Room actions, cross-platform acceptance and resource measurement remain open.
- [x] Task 2.15 / Plan: add a read-only candidate evidence view using `Controller::evidence`; show the exact validated diff, test outcomes and evidence revision, load asynchronously, and invalidate evidence when the run revision changes.
- [x] Task 2.15 / Red → Green: add an accessible, on-demand evidence action to the Room probe; collect existing `Controller::evidence` asynchronously, show the candidate, test outcomes/output and validated diff, and discard results from a stale run revision. A renderer/contract regression was introduced before the evidence renderer and reply path existed.
- [x] Task 2.15 / Verify locally: full default all-target suite passed (333 passed, 14 ignored); 21 focused Room/native UI/diff evidence tests passed; feature Clippy with warnings denied, formatting and source-layout pass. Touched Rust source/test files are below 500 lines. Remote push/PR CI is not awaited. Production UI migration remains incomplete and the probe is still opt-in.
- [x] Task 2.15 / Complete: the read-only evidence view is available in the native Room probe; production UI parity, app-window integration and macOS/Windows acceptance remain open.
- [x] Task 2.16 / Plan: advance the opt-in Rust Workspace probe toward the specified 1. Workspace settings → 2. Agent roles → 3. Review the plan flow (R-45/R-47 and R-151; SF-39/SF-40 and UC-17; DD-160/DD-161). Keep the shipped WebView path unchanged until workflow parity is verified.
- [x] Task 2.16 / Red: the revision-bound Prepare regression initially failed because the request builder was absent; step navigation also exposed an outdated AccessKit button contract.
- [x] Task 2.16 / Green: connect step navigation, the existing Rust plan-generation/progress/proposal-review path through `Room::dispatch`, team/coordinator saving, role-agent assignment and observed-model selection. Model choices come only from each registered profile's observed catalog; saved role rules pass through existing Rust validation.
- [x] Task 2.16 / Verify → Complete: 26 focused native UI tests, source-layout (500-line bound), feature Clippy with warnings denied, rustfmt, and `git diff --check` pass locally. Largest touched Rust file is `tests/native_ui_probe.rs` at 492 lines. Wiki and AgentMemory record the verified slice and its opt-in boundary. Production WebView replacement, cross-platform UI acceptance and resource measurement remain open.
- [x] Task 2.17 / Plan → Red → Green → Verify → Complete: expose registered agent choices and observed model catalogs in the Team step; save them in the existing RoleRules shape through the Rust workspace dispatcher. A save-contract test first failed while the role-aware path was missing; AccessKit verifies the role/model selector names. The generated planner already validates and applies these same rules. Included in Task 2.16's 26-test, Clippy, source-layout and formatting verification.
- [x] Task 2.18 / Plan (R-78, QAS-56/QAS-73, DD-86): bring per-profile quota badges and asynchronous model/quota refresh controls into the native Team step. Reuse the existing Rust metadata queue and authenticated CLI subprocesses; poll only while metadata work is active and keep refresh/actions independent per profile.
- [x] Task 2.18 / Red: the profile UI/request regressions first failed to compile because the native Team screen had no profile metadata controls.
- [x] Task 2.18 / Green: expose per-profile observed model counts, quota badges/tooltips, and accessible model/quota refresh actions; bind requests to the current snapshot revision and dispatch them through the bounded Rust worker. Refresh snapshots while metadata is active at the existing 1s cadence and use 5s while idle. Merge only matching observed catalogs so unsaved/new profile drafts survive.
- [x] Task 2.18 / Verify → Complete: 30 focused native UI tests, source-layout (500-line bound), feature Clippy with warnings denied, rustfmt, and diff checks pass locally. Largest touched Rust file is `tests/native_ui_probe.rs` at 492 lines. Wiki and AgentMemory updated. This is still opt-in probe behavior; custom-agent catalog editing, full profile editor, shipped UI replacement, and native platform/resource acceptance remain open.
- [x] Task 2.19 / Plan (R-67 → BG-25 → SF-55 → UC-55 → FR-51/NFR-25 → QAS-60 → DD-73): add native per-agent runtime preference editing for executable, JSON argv, input mode, session cap, and 1–60 minute quota cadence; reuse the existing native OS picker and save only the profile list so unrelated workspace drafts stay unsaved.
- [x] Task 2.19 / Red → Green → Verify → Complete: accessible editor/save/picker and persistence regressions were added first; cadence-only saves retain a ready proposal, executable changes clear stale observed catalogs and require review, and path picking does not launch a CLI. Focused native UI suites (33), quota preferences (2), source-layout, feature Clippy, formatting, diff checks and the 500-line bound pass locally. Wiki and AgentMemory updated. Provider switching and ID renames remain a separate R-68 slice.
- [x] Added the root `goal.md` with the requested delivery, architecture, TDD, documentation, tooling, memory, GitHub issue and release workflow.
- [x] Task 2.20 / Plan (R-68 → BG-26 → SF-56 → UC-56 → FR-52/NFR-26 → QAS-61 → DD-74): port complete provider-template replacement to the opt-in native Team editor; generate a collision-free provider ID, clear stale catalog data, and submit `renames` so coordinator, role, and fallback references follow the profile. Keep executable discovery filesystem-only and asynchronous/off the UI thread.
- [x] Task 2.20 / Red → Green → Verify → Complete: tests first failed for missing provider replacement and rename request support. The native selector now replaces the whole profile template, resolves executable paths on the bounded background worker without launching a CLI, and sends the backend reference rename map. Local coordinator/role/fallback drafts follow the new ID and persisted profiles are reloaded after save. Verification passed 36 native UI tests, 5 provider-switch tests, source-layout, feature Clippy, formatting, diff checks, and the ≤500-line bound (largest touched file: `profile_tools.rs`, 388 lines). Wiki and AgentMemory updated. Custom CLI protocol authoring stays in issue #12.
- [x] Task 2.21 / Plan (R-152 → BG-107 → SF-139 → UC-142 → FR-137/NFR-49 → QAS-148 → DD-162): issue #12 is classified as `enhancement`; define a machine-local, versioned JSON registry with declarative CLI invocation, JSONL/model/quota rules, explicit bounds, and no script/API-key execution. Preserve verified Rust process-control adapters for capabilities that cannot be safely declared as data.
- [ ] Task 2.21 / Task → TDD: **deferred until the production UI migration is active**. Implement the strict, symlink-safe registry loader and file diagnostics first, then bind validated definitions into the agent template registry. Add malformed/duplicate/boundary tests before parsing or UI integration.
- [ ] Task 2.21 / Verify → Complete: **deferred until the production UI migration is active**. Map custom JSONL event and quota declarations to normalized runtime data; preserve all built-in agent fixtures, auth boundaries and resource limits. Verify local tests, source-layout, Clippy, Graphify and cross-platform JSON/file handling; update the wiki/AgentMemory and commit/push each finished slice. Unsupported protocol declarations stay explicit failures rather than provider fallbacks.
- [ ] Task 2.22 / Plan — production native UI conversion (R-151 → BG-106 → SF-138 → UC-141 → FR-136 → QAS-147 → DD-160/DD-161): move the eframe/egui implementation from an opt-in probe into the actual Workspace and Agent Room launch paths in reviewable slices. Before changing the default launcher, inventory each shipped screen/action against the probe, define parity tests for approvals/settings/navigation/accessibility, and preserve the current WebView as fallback until the native path passes those contracts.
- [ ] Task 2.22 / Task → TDD: integrate one production screen at a time through `Room::dispatch` and the bounded background worker; keep process/filesystem waits off the UI frame thread. Test the real `ui-new`/`ui` launch paths, screen actions, keyboard/accessibility labels, bilingual strings, and no duplicate Room/controller creation.
- [ ] Task 2.22 / Verify → Complete: measure idle CPU and physical footprint against the shipped baseline; verify Korean IME, macOS and Windows behavior, app resources/licenses, and workflow parity. Remove WebView/owned UI JavaScript only after both windows and settings/workspace management are covered. Update AgentMemory/wiki, validate locally, and commit/push each complete slice; do not release a partial cutover.
- [x] Task 2.22 / Initial launch integration: the actual `ui-new` and `ui` commands now select Workspace and Agent Room surfaces explicitly. With the opt-in native feature they open eframe through one shared launcher and reuse the command's existing Rust `Room`; default builds still use the shipped native WebView shell.
- [x] Task 2.22 / Initial verification: 37 native UI tests across five suites, native-feature all-target Clippy (`-D warnings`), source-layout (500-line bound), default and feature all-target compilation, formatting, and diff checks pass locally. This validates launch-path wiring only; production default remains WebView and full UI parity is still open.
- [x] Task 2.23 / Plan → TDD: port Agent Room's human candidate decisions into the native surface. Approve/merge require on-demand evidence for the exact current revision, each action is explicitly confirmed, rejection requires a bounded reason, and requests carry the current candidate/revision into the existing Rust controller.
- [x] Task 2.23 / Red → Green: exact candidate/revision action payload tests and the stale-evidence confirmation regression were added first; the launch suite first failed to compile without the decision request, then the UI test caught an approval/merge confirmation that survived a revision change. The native controller now clears stale confirmations; backend revision, diff and candidate checks remain authoritative.
- [x] Task 2.23 / Verify → Complete: 41 tests across five native UI suites, native-feature all-target Clippy (`-D warnings`), source-layout, formatting and diff checks pass locally. Largest changed files: `room.rs` 448 lines, `native_room_render.rs` 392, `native_ui_probe.rs` tests 497. Scoped Graphify: 197 nodes / 383 edges. Wiki and AgentMemory updated. UI still runs only in the opt-in feature; shipped screen parity remains open.
- [x] Task 2.24 / Plan → TDD: port the Agent Room's Resume and Recover controls. Match current run-state gating; Recover requires explicit confirmation and leaves live/unknown process refusal to the existing Rust recovery guard. Bind both actions to the current revision and keep work on the existing background worker.
- [x] Task 2.24 / Red → Green: resume/recover request tests first failed to compile because the shared request builder was missing; the UI contract then exposed private confirmation state. The final controls preserve shipped state gating, revision-bound requests, explicit recovery confirmation, and clear the dialog when the run leaves `running`.
- [x] Task 2.24 / Verify → Complete: 43 tests across five native UI suites, native-feature all-target Clippy (`-D warnings`), source-layout, formatting and diff checks pass locally. Largest changed files: `room.rs` 455 lines, `room_actions.rs` 128, `native_room_render.rs` 464. Scoped Graphify: 214 nodes / 408 edges. Update wiki/AgentMemory and commit/push this slice; feature remains opt-in while broader parity is incomplete.
- [x] Task 2.25 / Plan → TDD: port the Agent Room's human-gated tool request panel. Display the exact tool/input/task/status from the Rust snapshot, allow one-time approve, reject, or refresh only for a pending request, confirm each decision, and bind the request to the live revision and exact request ID.
- [x] Task 2.25 / Red → Green: request tests first failed to compile without the exact-receipt request builder; the AccessKit panel test confirmed visible decision controls and caught a test assertion that confused text nodes with accessible button names. The corrected renderer displays the full bounded request input and clears confirmation on revision/status changes. Live decisions remain available only for active runs; idle approvals auto-resume after successful action completion.
- [x] Task 2.25 / Verify → Complete: 45 tests across five native UI suites, native-feature all-target Clippy (`-D warnings`), source-layout, formatting and diff checks pass locally. Largest changed files: `room.rs` 461 lines, `room_actions.rs` 334, `native_ui_launch.rs` 235, `native_ui_probe.rs` tests 497. Scoped Graphify: 220 nodes / 432 edges. Wiki and AgentMemory updated. The native path remains opt-in pending remaining workflow parity and platform acceptance.
- [x] Task 2.26 / Plan → TDD: port the Agent Room's read-only team briefing to native UI. Fetch through the existing Rust Room dispatcher on the background worker; show observed session/process state, work, last activity, availability restrictions, attention, and approval summary. No agent control or side effect is added.
- [x] Task 2.26 / Red → Green: the native rendering regression first failed because `State` had no briefing payload. The dispatcher integration test first used a startup controller, which correctly rejects Agent Room requests; changing it to open a completed run exercised the real `briefing` endpoint on the worker. The panel renders captured sessions and approval summaries with local timestamps and remains read-only.
- [x] Task 2.26 / Verify → Complete: 47 tests across five native suites, feature all-target Clippy (`-D warnings`), source-layout, formatting and diff checks pass locally. Largest changed files: `room.rs` 474 lines, `room_actions.rs` 334, `room_briefing.rs` 145, `native_ui_launch.rs` 311. Scoped Graphify: 232 nodes / 446 edges. CocoIndex is unavailable. Wiki/AgentMemory updated. Native UI remains opt-in pending remaining parity and platform acceptance.
- [x] Task 2.27 / Plan (UC-02, UC-04, UC-141): add explicit native review consent and start for the exact ready proposal. Render task assignments, owned paths, model, tests, repository base and digest before confirmation; bind the start request to the current startup revision and proposal digest. Preserve all existing backend validation and human approval recording.
- [x] Task 2.27 / Red → Green: request tests first failed because the revision-bound start request was missing. Added explicit consent showing goal, repository/base, digest, workspace mode, task agent/model/executable/arguments/permission/fallback, writable paths, and test command. Confirmation clears on revision/digest/phase change, and start routes through the bounded Rust worker. A native-worker integration fixture generated a real reviewed plan and verified the exact approved plan starts through `Room::dispatch`.
- [x] Task 2.27 / Verify → Complete: 50 tests across five native suites, feature all-target Clippy (`-D warnings`), source-layout, formatting and diff checks pass locally. Largest changed files: `native_ui_probe.rs` 456 lines, `workspace.rs` 404, `execution.rs` 123, `native_ui_launch.rs` 454. Scoped Graphify: 247 nodes / 471 edges. Wiki/AgentMemory updated; native prototype parity at that checkpoint was 12/25 (48%), 1 partial, 12 not started. Release remains WebView and 0/25 converted.
- [x] Task 2.28 / Plan (UC-28, UC-38, UC-141): add native task-plan editing for assignment, session model, instructions, owned paths, dependencies and test command. Support bounded add/remove, validate the edited typed plan, save against the current revision/digest, and require the updated plan to be reviewed and approved again.
- [x] Task 2.28 / Red → Green: added request validation first (missing export failed to compile), then rendered editable task fields. Invalid JSON argv remains editable until corrected. The dispatcher integration test creates a real ready proposal, refuses a stale digest, saves the edited plan, and verifies a new digest; the AccessKit test verifies accessible field names.
- [x] Task 2.28 / Verify → Complete: 54 tests across six native UI suites, feature all-target Clippy (`-D warnings`), source-layout, formatting and diff checks pass locally. Largest changed file is `src/ui/setup/dispatch.rs` at 496 lines. Updated the fixed denominator: prototype parity 13/25 (52%), one partial and 11 not started; release conversion remains 0/25. Wiki/AgentMemory updated; native UI remains opt-in pending production parity and platform acceptance.
- [x] Task 2.29 / Plan (GitHub #16, UC-02, UC-141): make the native Review surface display an explicit start-in-progress status immediately after approval, then route to Agent Room only after the report for the exact approved run exists. The shipped WebView consent path also needs progress before its start request resolves; the Rust transition remains the target and #9 will remove the WebView path.
- [x] Task 2.29 / Red → Green: pending-label and exact-run readiness tests first failed to compile without the shared Rust helpers. The transition retains the returned run path, polls asynchronously, refuses a prior run's report, opens the existing Room dispatcher, and loads its snapshot before replacing Review with Agent Room. Failed or unopenable runs stop the transition and show the error.
- [x] Task 2.29 / Verify → Complete: 57 tests across seven native UI suites, 11 compatibility tests across three suites, feature all-target Clippy (`-D warnings`), source-layout, formatting and diff checks pass locally. Largest touched Rust file is `workspace.rs` at 479 lines. Prototype parity stays 13/25 (52%), one partial and 11 not started; release conversion remains 0/25. Issue #16 awaits merge of the default-path follow-up below; #9 remains responsible for making the Rust UI the default. Wiki/AgentMemory updated and commit/push completed.
- [x] Task 2.29 / Default-path follow-up (GitHub #16): the shipped WebView consent handler now renders a localized start-pending status directly below the approve button before awaiting `action(start)` and keeps it busy while the accepted run opens; declined or failed requests clear it. The regression in `tests/start_feedback_runtime.cjs` reproduced the absent feedback before the fix. This compatibility path remains only until #9 ships the Rust UI by default.
- [x] Task 2.29 / Verify: the start-feedback runtime regression, planning-progress runtime test, five planning-feedback checks, Rust message/UI/pending tests, formatting and diff checks pass locally. macOS/Windows packaged behavior is not yet verified.
- [x] Task 2.30 / Plan (GitHub #15, UC-28): when an edited task plan differs from the reviewed digest, make the save action visually prominent and state that saving requires reviewing the new plan again. Preserve the existing disabled state when no edits exist or a save is pending.
- [x] Task 2.30 / Red → Green: the accessibility-tree regression first failed because the dirty state had no explicit next-step label. The native editor now exposes “Plan changes need review” and an accent-filled “Save changed plan and review again” action only for dirty drafts.
- [x] Task 2.30 / Verify → Complete: 58 tests across seven native UI suites, feature all-target Clippy (`-D warnings`), source-layout, rustfmt, diff and 500-line checks pass locally; largest touched files are 237 and 220 lines. Graphify updated the isolated UI graph to 562 nodes / 1,075 edges. CocoIndex incrementally indexed 519 files into 5,493 chunks with zero errors. Workflow parity remains 13/25 (52%) prototype and 0/25 release conversion. GitHub #15 remains open until the shipped UI includes the fix. Wiki/AgentMemory updated; commit/push completed.
- [x] Task 2.31 / Plan (GitHub #11, UC-16): make the active coordinator visible in native plan review with a pulsing status light, reusing the Room running-state color and repaint cadence. Keep terminal and non-running states static.
- [x] Task 2.31 / Red → Green: a regression first failed because the plan screen had no activity-color source. The shared planning module now returns a pulse color only for a running plan, and Review renders it as an accessible coordinator indicator while its existing 500 ms repaint keeps the pulse moving.
- [x] Task 2.31 / Verify → Complete: 59 tests across eight native UI suites, feature all-target Clippy (`-D warnings`), source-layout, rustfmt, diff and 500-line checks pass locally; touched files are 472, 26, 497 and 18 lines. Graphify updated the isolated UI graph to 596 nodes / 1,152 edges. CocoIndex indexed 521 files into 5,497 chunks with zero errors. Workflow parity stays 13/25 (52%) prototype and 0/25 release conversion. GitHub #11 remains open pending shipped UI verification. Wiki/AgentMemory updated; commit/push completed.
- [x] Task 2.32 / Plan (GitHub #14, UC-23): surface each newly pending Claude Code tool request immediately in the native Agent Room, with exact tool/task/input evidence and an explicit decision. Preserve the existing revision-bound confirmation, allow/deny validation, and inline request list; defer only the request the operator dismisses.
- [x] Task 2.32 / Red → Green: the new native UI regression first failed because pending receipts appeared only in the inline list. A per-request modal now displays exact request evidence and accessible allow/deny/defer controls. Allow and deny still require the existing second confirmation; deferring one request keeps it in the list and advances the next pending request.
- [x] Task 2.32 / Verify → Complete: 61 tests across nine native UI suites and five live Claude tool-decision integration tests pass; feature all-target Clippy (`-D warnings`), source-layout, rustfmt, diff and 500-line checks pass locally. Largest touched files are 481 lines (`room.rs`), 438 (`room_actions.rs`), 475 (`native_ui_launch.rs`) and 123 (`native_ui_tool_dialog.rs`). Graphify updated the isolated UI graph to 653 nodes / 1,272 edges. CocoIndex indexed 522 files / 5,512 chunks with zero errors. Workflow parity remains 13/25 prototype and 0/25 release conversion. GitHub #14 remains open until shipped UI verification; wiki/AgentMemory updated and commit/push completed.
- [x] Task 2.33 / Plan (CI regression): ensure every integration test that imports the optional `native-ui-probe` module is Cargo-gated by that feature, so the production-default `cargo build --all-targets --locked` remains valid.
- [x] Task 2.33 / Red → Green: the new Rust manifest contract first failed for the four missing Cargo test targets; all nine native UI integration targets are now explicitly gated by `native-ui-probe`. Platform validation runs all nine feature suites together using a literal YAML block, and the release-workflow contract checks the block style and target coverage.
- [x] Task 2.33 / Local Verify: default `cargo build --all-targets --locked`, default all-target Clippy, feature-enabled Clippy, source-layout, targeted rustfmt, diff checks and the nine UI suites plus release/manifest contracts (69 passed) are green. An initial full default all-target test run exposed one stale workflow assertion; it was corrected and the affected contract suites pass.
- [ ] Task 2.33 / Cross-platform Verify: Actions run 38838080638 passed macOS, including the default all-target build and test suite, but Windows failed the Rust release-workflow contract because the checkout's CRLF line endings did not match its LF-only assertion. Both workflow contract paths now normalize CRLF to LF, with a synthetic CRLF regression; verify the exact pushed source on Windows before closing this CI task.
- [x] Task 2.34 / Plan (UC-141, FR-136, QAS-147, DD-161; UI workflow #14): expose bounded cache preview and explicit digest-bound clearing from the native Workspace screen. Reuse existing Rust cache policy and `Room::dispatch` on the background request worker; keep protected work/evidence outside the clearable inventory. Do not block the UI thread, add a service, or enable destructive action before preview.
- [x] Task 2.34 / Red: add a feature-gated native cache contract covering the preview/clear request payloads, accessible summary/path rendering, and empty-cache state; it first failed because the native cache surface did not exist.
- [x] Task 2.34 / Red regression: the existing exact Workspace accessibility test then failed because it did not include the new cache control; update that shared button contract so the addition remains visible to assistive technology.
- [x] Task 2.34 / Green: connect the Workspace cache control to async preview, display reviewed disposable paths/size and protected or uncertain count, then clear only the exact preview digest through the existing Rust handler.
- [x] Task 2.34 / Verify → Complete: the background Room worker previews and clears a real disposable cache fixture while preserving `startup.json`; 6 cache-specific tests and all 12 native feature/workflow suites (76 passed) pass. The default all-target regression passed 518 tests with 14 ignored; the subsequent CRLF-adjusted `release_notes` suite passes 8 tests. Default all-target build, both default/feature Clippy (`-D warnings`), source-layout, formatting, diff and 500-line checks pass. CocoIndex: 525 files / 5,536 chunks; scoped Graphify: 698 nodes / 1,328 edges. Prototype parity is now 14/25 (56%), with 1 partial (4%) and 10 not started (40%); shipped/default UI remains 0/25 pending full parity and platform acceptance.
- [x] Task 2.35 / Plan (UC-141, FR-136, QAS-147, DD-161; UI workflow #3): finish the native registered-agent lifecycle by adding a trash-icon removal action with explicit confirmation. Save through the existing Rust `save_profiles` boundary, remove coordinator/role/fallback references using its established semantics, cancel editing of a removed profile, and disable removal during active metadata/profile-edit operations.
- [x] Task 2.35 / Red: extend native profile accessibility and lifecycle regressions for the remove control, explicit confirmation, reference cleanup and profile-registry request. The UI accessibility contract was observed failing before the remove action was implemented.
- [x] Task 2.35 / Green: confirmed removal updates the local profile draft, clears stale coordinator/role/fallback references, closes editing for the removed profile, and emits `SaveProfiles` through the existing asynchronous Rust dispatcher path.
- [x] Task 2.35 / Verify → Complete: all 12 native profile tests and 5 provider-switch persistence/reference tests pass; default `cargo check --all-targets`, feature Clippy (`-D warnings`), changed-file rustfmt, diff checks, and the explicit 500-line count pass. The broad feature test run was stopped after 120 passed / 2 ignored to avoid an unnecessary full-suite wait; focused profile and persistence tests are the completion evidence. CocoIndex indexed 525 files / 5,549 chunks; scoped Graphify is 714 nodes / 1,458 edges. Prototype parity is now 15/25 (60%), with 0 partial and 10 not started (40%); shipped/default UI remains 0/25.
- [x] Task 2.36 / Plan (R-39/R-40/R-88/R-89 → BG-17/BG-43/BG-44 → SF-33/SF-34/SF-75/SF-76 → UC-30/31/78/79 → FR-24/25/73/74, NFR-16 → QAS-31/32/84/85 → DDR-13 → DD-47/48/96/97; UI workflow #9): add one native workspace menu backed by the existing asynchronous `Room::dispatch` operations. Cover list/reopen/switch, named creation, remove-from-list, and confirmed archival deletion using exact name/path; surface backend refusals and leave the active workspace intact on failed actions.
- [x] Task 2.36 / Red: feature-gated tests first failed because the native workspace navigation module was absent. Contracts cover list/create/open/switch/forget/delete, discard confirmation, exact archive confirmation, accessible menu actions, and workspace reload.
- [x] Task 2.36 / Green: implemented native workspace navigation in `workspace/navigation.rs` (439 lines), reusing the existing request worker and Rust backend validation. Create/open/switch refresh the workspace snapshot asynchronously; forgetting only removes the registry entry; archival requires the exact workspace name and states project data is preserved.
- [x] Task 2.36 / Verify → Complete: 5 navigation, 4 workspace registry, and 8 release-workflow tests pass; default all-target check, native-feature all-target Clippy (`-D warnings`), source-layout (including the 500-line bound), formatting, and diff checks pass. Prototype parity is 16/25 (64%), 0 partial, 9 not started; shipped/default UI remains 0/25 pending full parity and platform acceptance. Issue #9 remains open.
- [x] Task 3.2 / TDD first slice: port all five agent-tools-guide checks to `tests/agent_tools_guide.rs`; the new Rust check first failed while the Python unittest file existed, then passed after its removal.
- [x] Verify first slice: 5 Rust guide tests, all 55 remaining Python contracts, source-layout, formatting, diff check and all-target Clippy pass.
- [x] Task 3.2 second slice: port the MIT license/manifest/README consistency contract into `tests/project_license.rs`; its guard first failed while the Python module existed, then passed after removal.
- [x] Task 3.2 third slice: port stable-release triggers, validation dependency, permissions, archive/checksum publication and pinned-action checks into `tests/release_notes.rs`; remove the redundant Python release-workflow contract.
- [x] Task 3.2 fourth slice: port PNG/ICO/ICNS/RGBA container and dimensions, embedded-titlebar artwork identity, and Cocoa/Windows shell icon contracts to `tests/app_brand.rs`; remove the Python unittest file.
- [x] Task 3.2 fifth slice: port UTF-8 text-I/O and embedded UI charset contracts to `tests/utf8_sources.rs`; remove the Python unittest module.
- [x] Task 3.2 sixth slice / TDD: replace the Python/Node update-note display contract with a Rust integration test; prove the text-binding/scroll contract and absence of the prior Python module.
- [x] Verify sixth slice: Rust all-target regression 503 passed, 14 ignored, 1 slow source-layout test filtered; all 43 remaining Python contracts pass; formatting, all-target Clippy, diff and changed-file line-limit checks pass.
- [x] Task 3.2 seventh slice / TDD: move i18n catalog integrity, placeholder parity, explicit source references, static-markup checks and legacy-helper checks from Python into Rust; retain the live language-switch/user-content runtime regression in the existing Rust test target until the production WebView UI is replaced. The Rust ownership guard failed first while the Python module existed.
- [x] Verify seventh slice: 5 Rust localization-contract tests and 3 existing message/runtime tests pass; all-target Rust regression passes 515 tests with 14 ignored and the one slow source-layout test filtered; all 38 remaining Python tests pass; the source-layout test passes separately; formatting, all-target Clippy, diff check and the 307-line test-file limit pass.
- [x] Cross-platform TDD / Red: exact-source run 38817585058 passed macOS but Windows `mcp_remote::streamable_http_reads_sse_without_waiting_for_server_disconnect` timed out at the fixture's 3-second per-request deadline; the focused macOS test passes.
- [ ] Cross-platform TDD / Green: relax only the slow-runner fixture deadline while retaining its open-SSE/no-EOF assertion, then rerun exact-source Windows and macOS CI.
- [ ] Task 3.2 remaining: migrate the other 19 Python contract modules and remove their runner/helper only after Rust equivalents pass.
- [ ] Task 3: finish exact-source cross-platform verification of Rust package assembly, license manifest, archive smoke checks and remaining release/manual tooling; then assess remaining Python verification paths.
- [ ] Verify: all workflows and cross-platform packages pass with no project-owned JS/Python runtime or build dependency; inspect archive contents and idle resource use.
- [ ] Complete: remove superseded authored JS/Python paths and CI steps, commit/push independently verified units, update documentation and release through the registered skill.

## GitHub #7 — custom CLI JSONL stream prefix
Trace: amends R-154 (see docs/README.md, requirement areas).

- [x] Plan: trace custom profile argv through subprocess stdout spooling, `Decoder::finish`, and the terminal `Result` gate. Keep JSON object/schema validation and successful-result requirements unchanged.
- [x] Red: a split-BOM custom JSONL fixture reproduced the same decoder error reported by the issue: `invalid JSONL at offset 0: expected value at line 1 column 1`.
- [x] Green: strip one optional UTF-8 BOM only at absolute stream offset zero; later BOMs, malformed text, invalid UTF-8, non-object JSON, and missing terminal results remain failures.
- [x] Verify: protocol tests, source-layout, formatting and warning-free Clippy pass locally; touched Rust files remain below 300 lines.
- [ ] Full all-features suite: local sandbox denies loopback binding in cooperative-memory fixtures and filesystem operations in folder-execution fixtures (`Operation not permitted`); rerun these environmental cases in the authorized CI runner.
- [ ] Optional follow-up: capture the registered CLI's sanitized first stdout line if the error persists, then verify the behavior in a packaged cross-platform run; provider-specific output was not available during this decoder-level fix.

## GitHub #32 — duplicate native-worker permission receipts
Trace: amends R-30 (see docs/README.md, requirement areas).

- [x] Plan: reproduce the macOS assertion that one guarded Claude task leaves two requests after parallel sibling tasks finish; trace receipt creation in `native_guard::coordinated_decision` and scheduler finalization.
- [x] Red: `cargo test --offline --locked --test native_worker compiled_native_worker_stops_before_the_command_and_retains_its_session_and_exact_request -- --exact --nocapture` failed with `requests.len() == 2` where the regression expected one actionable request.
- [x] Green: identify the native tool-call ID before recording the live request; on scheduler return, reuse the pending content-addressed receipt if its context is unchanged, or supersede it and create one fresh receipt when only the shared-workspace fingerprint changed.
- [x] Verify: assert a single active pending request, retain superseded history, reject approval using its stale ID, and approve only the current receipt. Focused native worker, live decision, coordinator request, Claude control and ledger suites pass locally; formatter and diff checks pass.
- [x] Complete: source-layout, all-target Clippy (`-D warnings`), formatting and diff checks pass locally; issue #32 progress and AgentMemory/wiki are updated. Existing modified source files `src/native_guard.rs` (312 lines) and `src/workflow/scheduler.rs` (472 lines) were already over the current 300-line target at this branch base; the responsibility-based module split remains outstanding under #9.

## GitHub #36 — failed plan retry timeout recovery
Trace: amends R-152 (see docs/README.md, requirement areas).

- [x] Plan: trace the “native response timed out; refresh” message to the interactive 15-second request default and inspect planning startup, baseline checks, polling, and retained-job feedback.
- [x] Task / Red: `planning_preparation_polls_use_the_plan_timeout` failed because snapshots used the 15-second timeout while planning progress was active.
- [x] Task / Green: use the existing five-minute bound for planning save, baseline inspection/actions, and snapshots while plan startup is active; keep automatic polling and replace the nonexistent manual-refresh instruction with localized recovery guidance.
- [x] Verify: Rust `planning_progress` (5/5), full `cargo test --all-targets`, source-layout, all-target Clippy (`-D warnings`), rustfmt and diff checks pass locally. The first macOS CI run exposed two Python harnesses coupled to old `ensureBaseline()` and `poll()` lexical context; updated the harnesses for the timeout parameter and `planStarting` state. Exact regressions (2/2) and the full Python suite (38/38) pass locally. Actions run 39203396990 passed all four macOS/Windows validation and native-package jobs. Live slow-filesystem behavior remains unverified.
- [x] Complete: update #36, LLM Wiki and AgentMemory; commit/push the issue branch and open draft PR #37 (`Fixes #36`). The issue stays open for review and later integration into the Rust-native UI branch.

## GitHub #13 — local company build label
Trace: amends R-155 (see docs/README.md, requirement areas).

- [x] Plan: keep `Cargo.toml` numeric; use a tracked empty suffix file for local builds, display through `update::current()`, and reject non-empty suffixes at Rust package assembly. Preserve numeric update comparison and protocol client versions.
- [x] Task / Red: add unit coverage for `0.1.25.company_name`, invalid labels, and package refusal; initial focused test failed because the suffix formatter was not implemented.
- [x] Task / Green: wire the validated compile-time suffix into both titlebars and keep release artifacts unsuffixed by construction.
- [x] Verify: version helper and package-safety unit tests pass; update (4), titlebar (1), package (8), UI (5), and source-layout tests pass; formatting and all-target Clippy pass. A temporary `company_name` compile confirmed both titlebars and numeric update comparison; suffix file was restored empty.
- [x] Complete: update AgentMemory/LLM Wiki, commit/push issue branch `codex/issue-13-company-version`, and open PR #46 referencing #13; keep issue open until merge review completes.
## GitHub #12 — per-agent declarative custom CLI settings

- [x] Plan: audit `AgentProfile`, JSON workspace export/import, event decoding and quota callers first. Existing argv/environment/parser settings already are per profile; the remaining custom-agent gaps were fixed event-name/session fields and quota's Claude/Codex-only eligibility/query branches. Keep native provider defaults and avoid a parser DSL.
- [x] Red: add JSON profile mapping tests for event names/session pointers and a quota Snapshot JSON Pointer test; confirm failure before adding profile-aware parsing and quota support.
- [x] Task / Green: add backward-compatible `event_types`, `session_id_pointer` and optional `quota_command` (`args`, bounded timeout, output pointer). Route execution, streaming progress, recovery and coordinator plan parsing through the profile decoder. Run configured quota argv without a shell and validate retained JSON output. Rust quota due/status and `quota-refresh` include configured custom CLIs; current WebView quota controls remain Claude/Codex-only pending the R-151 Rust UI migration.
- [x] Verify: after merging current `origin/main` (including #44), `cargo test --locked --all-targets -- --quiet --test-threads=1` passes locally (180 suites, 542 passed, 0 failed, 14 ignored); focused issue/regression tests 47/47, all-target Clippy, rustfmt, diff checks, and the source-layout 300-line ceiling pass. The full suite needed local loopback access for cooperative-memory fixtures; serial execution avoids shared temporary-workspace collisions. Changed Rust source/test modules are split to 300 lines or fewer. Cross-platform CI remains required before merge.
- [x] Complete: document the normalized Snapshot contract and JSON example; update AgentMemory and LLM Wiki (`knowledge/wiki/custom-cli-profiles.md`); merge latest `origin/main` without rewriting the issue branch and push PR #48. Existing native CLI parsers and provider-specific quota formats remain built-in defaults; custom quota output must be normalized to Snapshot by the CLI or a local wrapper. Rust quota scheduling and CLI refresh support custom profiles; the current WebView quota controls remain limited to Claude/Codex pending R-151. No JavaScript or Python changes are included relative to `origin/main`. Keep issue #12 and PR #48 open for review.
## GitHub #44 — blocked task timeout feedback and automatic resume
Trace: amends R-153 (see docs/README.md, requirement areas).

- [x] Plan: trace the repeated wall-timeout path, run report/error banner, retained per-attempt artifacts, scheduler stop gate and terminal blocked status.
- [x] Task / Red: add a one-time timeout worker fixture and assert automatic retry; confirm the test failed because the task was `blocked` instead of reaching review.
- [x] Task / Green: preserve timeout count and attempt artifacts; retry as pending after `min(timeout, 60s)`, audit and surface timeout feedback, report terminal blocked causes, and honor Stop before relaunch.
- [x] Verify: focused timeout/stop regressions, full local Rust tests (180 suites, 542 passed, 0 failed, 14 ignored), source-layout (300-line ceiling), rustfmt and all-target Clippy pass on the integrated branch. The existing JavaScript run banner remains unchanged from `origin/main`; inspect final diff before pushing. Port the same behavior and trace to the issue-linked Rust-native branch.
- [ ] Complete: push issue-linked main PR, integrate it before porting to the issue-linked Rust branch, locally verify and open the Rust PR; update #44 and LLM Wiki/AgentMemory only after both branches are complete.

### GitHub #50 — Continuous finalization progress

- [x] Plan: R-156 → BG-111 → SF-143 → UC-146 → FR-141 → QAS-152 → DD-166; preserve distinct evidence review, human approval, and final application gates.
- [x] Red: the regression test fails because the run board has no explicit merge stage.
- [x] Green: add Verify → Merge → Workspace stages, localized merge progress, and a visible busy primary action.
- [x] Verify local contracts: focused UI and message tests, JavaScript syntax, formatting, and whitespace checks pass.
- [x] Verify default UI: JS behavior merged to `main` in PR #51.
- [ ] Verify Rust parity: PR #55 targets `rust`; inspect the packaged native UI and reduced-motion behavior before merging; keep #50 open until this separate UI is accepted.
- [ ] Complete: close #50 only after the Rust UI parity review is complete.

## GitHub #52 — recover from overlapping generated phase scopes
Trace: amends R-190 (see docs/README.md, requirement areas).

- [x] Plan: trace the phase validation error to coordinator output that assigned the same `score:` scope to two tasks; preserve overlap rejection as a safety boundary.
- [x] Red: deterministic coordinator fixture returned duplicate `score:` scopes and reproduced `phase 01-game-selection: unsafe or overlapping scope: score:`.
- [x] Green: retry once with the exact validation error and request literal, disjoint file/directory scopes; keep the first attempt's logs and retain rejection if the correction is still invalid.
- [x] Verify: overlap-repair, schema, phased-planning and MCP-planner suites pass locally; rustfmt and diff checks pass. All touched Rust source and test files are ≤300 lines.
- [x] Complete: PR #53 merged to `main`; PR #54 merged to `rust`; GitHub issue #52 is closed.

## GitHub #56 — wait through transient SQLite writer contention
Trace: amends R-157 (see docs/README.md, requirement areas).
- [x] Plan: Windows package smoke run `39309528729` showed one of three concurrent tasks failing with `database is locked`; `Store::open` and read-only snapshots both used a two-second timeout.
- [x] Task / Red: add `state_contention`; it failed after 2.5 seconds of a held writer lock with the current timeout.
- [x] Task / Green: use one ten-second SQLite busy timeout for both run connection modes, preserving existing transaction and error semantics.
- [x] Verify local regression and suite: `state_contention` passes; all-target default Rust suite passes (182 suites, 548 passed, 0 failed, 14 ignored); `source_layout` passes.
- [x] Verify structure and formatting: `src/state.rs` 174 lines, `src/state/records.rs` 252 lines, regression test 56 lines; rustfmt and `git diff --check` pass.
- [x] Verify: all-target Clippy with `-D warnings` passes.
- [x] Verify macOS: exact 11,116,528-byte package passes all four shared/worktree × Git/folder smoke cases (three tasks and tests each); approved merge succeeds and unapproved merge is refused. Archive SHA-256: `7c5930b7fec85bba72e45ee3574beb9f077bfb5e9c091d4e713a133fe0945fa4`. Evidence: `docs/evidence/issue56-macos-package.json`.
- [ ] Verify Windows: exact package smoke on the issue-linked PR.
- [ ] Complete: push the issue-linked branch, merge the main PR, port the fix to the issue-linked Rust branch, verify both, and close #56.

## GitHub #59 — Reduced-motion native activity indicators

- [x] Plan: trace the existing `R-17` / `NFR-10` / `QAS-21` / `DD-17` requirement. Use egui's zero `animation_time` as the native UI animation-off signal; make no claim about OS-level preference detection.
- [x] Red: add a repaint-observer regression and confirm reduced-motion task rows still request the 500 ms pulse repaint.
- [x] Green: keep running status green and static when animation is off; gate pulse-only repaints while retaining the independent workspace elapsed-time/output refresh.
- [x] Verify focused native UI regressions (19 passed), source-layout limit, and `git diff --check`. Preserve `RequestWorker`'s existing public path while splitting touched source modules below 300 lines.
- [x] Verify: full native-feature test suite, all-target Clippy with warnings denied, focused reduced-motion regressions, source-layout, rustfmt, and `git diff --check` pass locally. Loopback-only mock tests ran with sandbox network approval.
- [x] Verify scope: egui animation suppression is covered; OS-level reduced-motion preference detection is not claimed or verified.
- [ ] Complete: merge the issue-linked main PR, port to the issue-linked `rust` branch, verify both and update issue #59.

## GitHub #62 — Declarative custom CLI model and result profiles
- [x] Plan: R-158 → BG-113 → SF-145 → UC-148 → FR-143/NFR-53 → QAS-154 → DDR-19 → DD-168; preserve native provider defaults and use profile data for additional CLI behavior.
- [x] Red: add profile/workspace JSON round-trip, model restriction, result-pointer/error-condition, option omission, resume-session, and reassignment-validation tests before implementation.
- [x] Task / Green: add explicit optional custom model discovery, generic option templates/defaults/task overrides, standardized result extraction/error detection, and matching Rust settings/task UI. Keep unresolved argument groups omitted.
- [x] Verify locally: focused profile, plan, protocol, native UI, folder execution, and coordinator suites pass; full serial native-feature all-target suite passes; all-target check and Clippy pass; Rust source/test ceiling is 300 lines and `git diff --check` is clean.
- [ ] Complete: finish architecture/wiki/manual documentation, commit and push issue-linked `main` PR, then port the same change to an issue-linked `rust` PR and verify both branches. Keep #62 open until both PRs are reviewed and merged.

### Read-only run loading — GitHub #65
Trace: amends R-157 (see docs/README.md, requirement areas).

- [x] Plan: PR #55 macOS failure → root cause `workflow::load` write-capable open racing run start-up.
- [x] Task/TDD Red: `tests/workflow_load_readonly.rs` (schema untouched by `load`) failed first; `active_feedback` now reports an early run error instead of a 20 s timeout.
- [x] Task/Green: `load` uses `Store::read_only_snapshot`; `active_feedback` 30/30 (was ~1 failure in 15).
- [ ] Verify: full suite, fmt, Clippy, CI on both platforms; same fix on the `rust` line (separate PR).


### Messenger re-notification — GitHub #72
Trace: amends R-43 (see docs/README.md, requirement areas).

- [x] Red: `tests/messenger_renotify.rs` — `failed → failed → running → failed` must deliver two messages.
- [x] Green: record every reported state; send only for notifiable ones.
- [x] Verify: messenger suites, fmt, clippy `-D warnings`.

### Run-screen feedback while running — GitHub #95
Trace: amends R-09 (see docs/README.md, requirement areas).
### Quota reset time zones — GitHub #82
Trace: amends R-127 (see docs/README.md, requirement areas).
### Update download cleanup — GitHub #80
Trace: amends R-126 (see docs/README.md, requirement areas).
### MCP header references — GitHub #84
Trace: amends R-90 (see docs/README.md, requirement areas).
### Case-insensitive task scopes — GitHub #79
Trace: amends R-05 (see docs/README.md, requirement areas).
### Command policy fail-closed forms — GitHub #83
Trace: amends R-08 (see docs/README.md, requirement areas).

- [x] Red: `tests/guard_command_forms.rs` — obfuscated network commands and inline interpreter code must ask; ordinary commands stay automatic.
- [x] Green: `src/guard/forms.rs` (glued quotes, `$` expansion, inline-code interpreters).
- [x] Verify: guard suites, full suite, fmt, clippy `-D warnings`.
### Messenger explicit approval parsing — GitHub #81
Trace: amends R-43 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Pending-task edits during a run — GitHub #103
Trace: amends R-121 (see docs/README.md, requirement areas).
### Live agent activity — GitHub #100
Trace: amends R-159 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Coordinator chat — GitHub #115
Trace: amends R-161 (see docs/README.md, requirement areas).
### Room focus follows progress — GitHub #109
Trace: amends R-160 (see docs/README.md, requirement areas).
### Activity line fixed slot — GitHub #117
Trace: amends R-159 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Typed lease contention — GitHub #1141

- [x] Plan: trace R-23 / SF-20 / UC-17 / QAS-18 / DD-35 across kernel acquisition, native UI error mapping and workflow waits.
- [x] Task: introduce a typed lease error and reuse one monotonic wait budget for synchronous and asynchronous workflow operations.
- [x] Verify: exercise a genuine hold, a non-contention I/O failure, a three-second lock holder, and async scheduler responsiveness.
- [x] Complete: prepare the verified review branch for the 0.2.26 release batch.

### Downward update arrow — GitHub #127
Trace: amends R-126 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Update repository setting — GitHub #130
Trace: amends R-126 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Coordinator triage of failed tasks — GitHub #135

- [x] Requirement chain R-163 to DD-173, red tests, widened repairable, verify.
- [ ] Follow-up: coordinator decisions while an account is out of quota.

## #1137 Fall back when the coordinator account is restricted

- [x] Plan: extend the existing coordinator invocation and quota decision paths (DD-60, DD-132, DD-171, DD-173). Keep the configured profile, execution plan, and approval authority unchanged.
- [x] Task: reuse profile fallback policies for planning, chat, review, and verification judgments; report the acting agent and restriction reason.
- [x] Verify: reproduce the missing planning fallback, then exercise cached and live account restrictions, safe chat arguments, review approval, chain exhaustion, and primary recovery. Check English and Korean receipts in the desktop UI simulator.
- [x] Complete: prepare the issue-linked change for the locally verified 0.2.26 review batch.

### Step lessons — GitHub #138

- [x] Requirement chain R-164 to DD-174, red tests, recording, prompt delivery, Agent Room list (verified in the browser), manual.

### Worktree cleanup — GitHub #143
Trace: amends R-05 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Collapsible task detail — GitHub #146
Trace: amends R-165 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Coordinator guardrail step 1: decision record — GitHub #149

- [x] Requirement chain R-166/R-167 to DD-176/DD-177, red tests, decision list, room rendering (verified in a browser with a real repaired run).
- [ ] Step 2 launch gate; step 3 typed amendments with validator, undo and budget; step 4 charter and drift check.

### Coordinator guardrail step 2: launch gate — GitHub #149

- [x] R-168 to DD-178, red tests, gate before create_dir, manual.
- [ ] Step 3 typed amendments with validator, undo and budget; step 4 charter and drift check.

### Coordinator guardrail step 3: typed amendments — GitHub #149

- [x] R-169 to DD-179, red tests, validator, budget, undo, decision rows, Undo button.
- [ ] Step 4 charter and goal-drift check.

### Coordinator guardrail step 4: charter and goal drift — GitHub #149

- [x] R-170 to DD-180, red tests, charter record, drift limit, evidence, scope-recovery update.
- [x] All four steps done; the issue closes with this change.

### CI test stability — GitHub #156

- [x] Plan — R-171 → BG-123 → SF-158 → UC-161 → FR-156/NFR-65 → QAS-167 → DDR-31 → DD-181. CI failures show readiness assumptions across Windows process containment, cooperative workers and timeout cleanup.
- [x] Red evidence — GitHub #156 records Windows `grandchild.pid` missing, cooperative directive rejected before an active addressed attempt, and local timeout tests failing only under load; each passed alone or on rerun.
- [x] Task — replace file-only readiness with markers plus active workflow state; use a bounded marker wait for process fixtures; replace the cold PowerShell tree fixture with a deterministic Rust child process; split touched test files to keep each below 300 lines.
- [x] Verify — local `cooperative_worker`, `process_timeout`, `process`, `windows_containment` and `source_layout`: 20 passed across five suites; Rustfmt and diff checks pass. Windows-specific test is cfg-gated and remains pending Windows CI.
- [ ] Complete — run repeated load checks and Windows CI on the issue-linked PR, merge into main only after green CI, then port and verify on the Rust migration branch before closing #156.
### Round credit display — GitHub #162
Trace: amends R-75 (see docs/README.md, requirement areas).

- [x] Red-first tests, green fix, verify (suite, fmt, clippy).

### Feedback to the coordinator — GitHub #165

- [x] R-172 to DD-182, red tests, request module, review operator note, action and room wiring (clicked in a browser).

### Rust review policy — GitHub #169

- [x] Plan: review the Google Rust Style Guide against the repository (read-only measurements on `main` at `b7fa27a9`); adopt sixteen review rules for new and changed code, exclude Chrome/Fuchsia-specific, unstable and library-only rules, add no executable gate (every candidate lint fails on many existing sites).
- [x] R-174 to DD-185 added to documents 01 to 06 and the new `docs/13-rust-review-policy.md`; README map and traceability row; CHANGELOG. No source or test file changes, so there is no Red test; the measured baseline is recorded in the policy.
- [x] Verify: `cargo fmt --check`, `cargo test --test source_layout --test public_docs` and `git diff --check` pass locally.
- [x] Complete: merged into `main` (pull request #170) and ported to the Rust migration line (pull request #171, `Related to #169`). Open follow-up (not part of #169): the `SAFETY:` comment pass became GitHub #172.

### Safety comments on every unsafe site — GitHub #172

- [x] Plan: R-175 to DD-186 added; red baseline on macOS with `-W clippy::undocumented_unsafe_blocks`: 85 violations (58 in `src/`, 27 in `tests/`); Windows-only sites are counted by Windows CI.
- [x] Task: safety comments on all `unsafe` blocks and `unsafe impl` in `src/` (cocoa, icons, pickers, process, leases, guard, quota terminal, availability watcher, job object); `icons.rs` split into `icons/macos.rs` and `icons/windows.rs` for the 500-line limit; `geteuid` called once in `leases.rs`; the `BITMAPINFOHEADER` struct update replaced by direct field assignment.
- [x] Decision: test targets are excluded from the gate (26 environment mutations are not sound by a local invariant); the gate is a CI step, not a `Cargo.toml` entry.
- [x] Verify (macOS): the gate command reports zero for `--lib --bins`, with and without `native-ui-probe`; `cargo fmt --check` passes.
- [x] Verify (Windows): the new CI step, Clippy, tests and package build pass on `windows-latest` (pull request #173).
- [x] Complete: merged into `main` (pull request #173) and ported to the Rust migration line (pull request #174, `Related to #172`); the file count in `docs/13-rust-review-policy.md` is corrected to 17. Open follow-up: environment mutation in test binaries (26 calls) is excluded from the gate.

### Test environment mutation — GitHub #176

- [x] Plan: R-176 to DD-187 added; red baseline on macOS with `-W clippy::undocumented_unsafe_blocks` over `--tests`: 30 violations in 22 files (26 environment-mutation blocks in 18 files, 4 other `unsafe` calls); `tests/windows_icons.rs` and other Windows-only sites are counted by Windows CI.
- [x] Red: `tests/env_guard.rs` for the helper (restore on drop, serialization, panic does not poison); failed to compile before `tests/support/env.rs` existed, passes after.
- [x] Task: `tests/support/env.rs`; the 19 test files use it (`HOME_LOCK` and `PICKER_ENV` removed); `SAFETY:` comments on the other test `unsafe` calls (`kill`, `waitpid`, `mkfifo`, `signal`, `TerminateProcess`).
- [x] Task: CI gate and `docs/10` command cover `--tests`; `docs/13` exclusion paragraph replaced by the helper description; CHANGELOG entry.
- [x] Verify (macOS): the gate with `--tests` reports zero; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, the full `cargo test --all-targets` (228 suites) and six repeated runs of the 23 changed suites pass. `git grep` finds `set_var` / `remove_var` only in the helper and `src/update.rs`.
- [x] Verify (Windows): Windows CI covers `tests/windows_icons.rs` and the Windows branch of `tests/availability_watcher.rs`, which cannot be compiled locally.
- [x] Complete: merged into `main` (#177) and ported to the Rust migration line (#178, `Related to #176`).

### Prompt optimizer skill — GitHub #180

- [x] Plan: R-177 to DD-188 added; upstream skill pinned at `getsentry/skills@d18b7aa8` (Apache-2.0), vendored unmodified under `third_party/prompt-optimizer/`.
- [x] Red: `tests/prompt_optimizer.rs` (prompt, bounds, vendored sums; failed to compile before `src/prompt_optimizer.rs`), `tests/prompt_optimizer_ask.rs`, `tests/startup_optimize.rs`, `tests/optimize_ui.rs` with `tests/optimize_runtime.cjs`, and package license assertions in `tests/release_package.rs` (failed before the package copied the license).
- [x] Task: `src/prompt_optimizer.rs`, `optimize` worker command, `Request::OptimizeGoal`, snapshot result, page button and dialog (`optimize.html`, `optimize.js`, `optimize.css`), English and Korean texts, package license and notice, manuals (Markdown and regenerated HTML), CHANGELOG, `.gitattributes` keeps the vendored bytes unconverted.
- [x] Verify (macOS): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, the unsafe-comment gate and `cargo test --all-targets --no-fail-fast` report no failure. Not verified: the dialog's appearance in a real window and a run against a real coordinator.
- [x] Verify (Windows): CI on #181 and #182 passed on windows-latest.
- [x] Complete: merged into `main` (#181) and ported to the Rust migration line (#182, `Related to #180`).

### Guide and manual in Settings — GitHub #184

- [x] Plan: R-178 to DD-189 added.
- [x] Red: `tests/agent_tools_guide.rs` expects both buttons in the Settings dialog and neither in the workspace menu script.
- [x] Task: buttons in `startup.html`, handlers and menu removal in `startup.js`, manuals, CHANGELOG.
- [x] Verify (macOS): fmt, clippy, the Rust suite and the Python tests report no failure (CI first caught the Python UI contract).
- [x] Verify (Windows): CI on #186 passed on windows-latest.
- [x] Complete: merged into `main` (#186); the Rust line port is tracked in #188.

### Coordinator chat as a CLI transcript — GitHub #185

- [x] Plan: R-179 to DD-190 added; scope chosen by the user: kept conversation and terminal-style screen (no long-lived stdin session).
- [x] Red: `tests/chat_history.rs`, `tests/chat_prompt.rs` (clipping, `next_turns`), `tests/startup_chat.rs`, `tests/chat_runtime.cjs`, `tests/chat_ui.rs`.
- [x] Task: `chat::history/next_turns`, `chat`/`chat_history`/`chat_reset` requests, `chat.js` transcript, New conversation, messages, manuals, CHANGELOG.
- [x] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite and the Python tests report no failure. Not verified: the panel's look in a real window and a run against a real coordinator.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main`. The `rust` branch has no coordinator chat; the native chat is on Codex's #9 branch and is tracked in #189.

- [ ] Complete: merge into `main`, then port to the Rust migration line with `Related to #184`.

### Remove static labels — GitHub #190

- [x] Plan: R-180 to DD-191 added; footer line deleted per user decision.
- [x] Test: `tests/static_labels.rs` asserts the markup, styles and keys are gone (written with the removal, not run red first).
- [x] Task: markup, styles and keys removed from both pages and catalogs; CHANGELOG.
- [x] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite and the Python tests report no failure. Not verified: the screens in a real window.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main`, then port to the Rust migration line with `Related to #190`.



### Chat survives a request timeout — GitHub #197

- [x] Plan: R-181 to DD-192 added.
- [x] Red: `tests/chat_runtime.cjs` timeout cases failed with the question rolled back.
- [x] Task: `resync` in `src/ui/chat.js` reloads the stored conversation after a failed send; `tests/chat_async.rs` drives a slow fake coordinator through the application (send returns at once, second send refused, late answer, follow-up carries history).
- [x] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite and the Python tests report no failure. Not verified: a real window and a real coordinator; why a native reply takes more than 15 s is not found.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main`. The Rust line has no coordinator chat; Codex's native chat is #189.

### Request diagnostics log and guide — GitHub #200

- [x] Plan: R-182 to DD-193 added.
- [x] Red: `tests/request_diagnostics.rs` failed (no log existed).
- [x] Task: `src/ui/diagnostics.rs`, `Room::dispatch` wrapper, request kind in the timeout notice, decision table in both manuals (HTML regenerated).
- [x] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite and the Python tests report no failure. Not verified: a log from a real timeout; the cause of the 15 s delay is still unknown.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main`, then release v0.1.39.

### Coordinator chat avoids repository revision lookup — GitHub #234

- [x] Plan: apply existing R-181 / QAS-179 / DD-192; keep the 15-second UI behavior and preserve active-job checks.
- [x] Red: a temporary Git shim delayed `rev-parse HEAD` by 4 seconds; chat dispatch waited 8.17 seconds because the request and launcher each repeated the lookup. A stale saved-context regression also failed because the fast path accepted a request after the goal changed; the chat UI contract test failed because it sent the general revision instead of a chat-specific token.
- [x] Task: keep chat ahead of the Git HEAD check, but require a separate `chat_revision` over saved state and proposal evidence (excluding only repository HEAD). Snapshot exposes it and the chat UI sends it. Reject stale chat before checking/launching the coordinator; mutation requests retain the full HEAD-bound revision.
- [x] Verify: stale saved goal is rejected; the slow-`rev-parse` acceptance regression remains green; `startup_chat`, `request_diagnostics`, and source layout pass 8 tests; `chat_runtime.cjs`, Clippy, rustfmt, diff check, and 300-line limits pass locally.
- [ ] Verify: exact packaged macOS/Windows checks for updated PR #240 and ported PR #239. Obtain the affected installation's request log to distinguish native dispatch delay from an external coordinator delay.
- [ ] Complete: merge the main fix and confirm the corresponding implementation in the Rust migration PR before closing #234.

### CLI I/O protocol (acio) design — GitHub #205

- [x] Plan: R-183 to DD-194 and DDR-38 added; `docs/cli-io-protocol.md` is the specification.
- [x] Task: `schemas/cli-io/v1` input, event and describe schemas with the valid and invalid examples and a minimal CLI example; task types (`extract`, `summarize`, `analyze`, `code`, `agentic`, `creative`) with per-model resolution.
- [x] Verify: every example is accepted or rejected as expected by a draft 2020-12 validator (run locally with python `jsonschema`; no Rust checker exists yet); the minimal CLI's output validates.
- [x] Review: the user answered the open questions on 2026-10-28 (decisions in §14: bidirectional in v1, per-agent settings for in-house CLIs, coordinator sets `task.type`, roles table shows effort and fit).
- [ ] Next: implementation phases 1 to 6 of the document, each as its own issue and PR.

### acio 1/6: schemas in the binary, checker, io commands — GitHub #207

- [x] Plan: R-183 to DD-195 (design PR #206); this step is phase 1 of `docs/cli-io-protocol.md` §13.
- [x] Red: `tests/cli_io.rs` did not compile before `src/cli_io.rs` existed.
- [x] Task: `src/cli_io.rs` (embedded schemas, `validate`), `src/cli_io/{check,pattern,timestamp,stream}.rs` (JSON Schema subset checker, regex subset, RFC 3339, stream rules), `src/commands/io.rs` (`io schema|validate`), manual command rows, CHANGELOG.
- [x] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite and the Python tests report no failure.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge after the design PR #206 (this branch is stacked on it).

### acio 2/6: runtime, protocol setting, control channel — GitHub #208
Trace: amends R-183 (see docs/README.md, requirement areas).

- [x] Plan: phase 2 of `docs/cli-io-protocol.md` §13; the setting is `protocol: acio` on a custom profile (not a new `Provider`, which would have touched 25 match sites).
- [x] Red: `tests/acio_runtime.rs` did not compile before `src/acio.rs` existed.
- [x] Task: `AgentProfile.protocol`, `Decoder` mapping, `acio::run` (event validation, decisions with a timeout that denies, ordered control queue, user message, cancel line), `process::run_controlled_outbound`, `acio::describe`, `io describe`, manual rows, CHANGELOG.
- [x] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite and the Python tests report no failure.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main` after #213. Not yet connected: nothing in the UI or the workflow starts an acio run; that is phases 3 and 4.

### acio 3/6: agent characteristics as settings — GitHub #209

- [x] Plan: phase 3 of `docs/cli-io-protocol.md` §13; R-183 / FR-173 / DD-195.
- [x] Red: `tests/adapter_golden.rs` recorded the argument lists of every built-in CLI from the old code first (`tests/data/adapter_golden.json`); `tests/agent_settings.rs` did not compile before `src/agent_settings.rs`.
- [x] Task: `src/agent_settings.rs` (types, embedded presets for claude, codex, opencode, merge patch, `settings_for`), `src/adapters.rs` rebuilt on the presets (no provider branches), `AgentProfile.agent_settings`, agent schema extended (`executable`, `full_access`, `resume.bare_argv`, `model_aliases`, `selectors`, `direct_folder`, `label`), presets rewritten to match the old behavior exactly, CHANGELOG.
- [x] Verify (macOS): the golden file and all existing adapter tests pass unchanged; fmt, clippy, the unsafe-comment gate, the Rust suite and the Python tests report no failure.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main`. Not yet consumed: `options`, `response_schema`, `control` and `capabilities` settings (phases 4 and 5); Claude and Codex event decoding stays code.

### acio 4/6: task types in plans, per-model resolution, review display — GitHub #210
Trace: amends R-183 (see docs/README.md, requirement areas).

- [x] Plan: phase 4 of `docs/cli-io-protocol.md` §13 (FR-172 implemented as FR-174); decisions of 2026-10-28: the coordinator sets `task.type`, no operator control for now, the roles table shows efforts and fit.
- [x] Red: `tests/task_types.rs` and `tests/task_profile_ui.rs` did not compile or failed before the code existed.
- [x] Task: `plan::TaskType` and `Task.task_type`, planner schema and prompt, `src/task_profile.rs` (resolution and warnings), worker applies the result and records `task_profile`, snapshot `task_profiles`, page (task kind and effort, type kept on edit, model hint), messages EN/KO, manuals, CHANGELOG.
- [x] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite, the Python and node tests report no failure.
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main` after #215 (stacked). Not changed: `execution_options` are still dropped when the page rebuilds a task on edit (existing behavior); the native UI (Codex #9 track) does not show task kinds.

### acio 5/6: prompts assembled as Document, Task, Format — GitHub #211
Trace: amends R-186 (see docs/README.md, requirement areas).

- [x] Plan: phase 5 of `docs/cli-io-protocol.md` §13 (FR-175); the user's order "Document - Task - Format".
- [x] Red: `tests/prompt_order.rs` failed to compile before `planner::plan_prompt` existed and asserted the old order.
- [x] Task: `chat::build_prompt`, `prompt_optimizer::build_prompt` and the planner prompt (now `src/planner/prompt.rs`, a pure function) rebuilt in the new order with their wording kept; CHANGELOG.
- [x] Verify (macOS): the existing chat and optimizer prompt tests pass unchanged; fmt, clippy, the unsafe-comment gate, the Rust suite, the Python and node tests report no failure. Not verified: answer quality with a real coordinator (only the placement changed).
- [ ] Verify (Windows): CI.
- [ ] Complete: merge into `main` after #216 (stacked).

### acio 6/6: `io conformance` and the "Integrating a CLI" chapter — GitHub #212

- [x] Plan: phase 6 of `docs/cli-io-protocol.md` §13 (FR-171, DD-194); checks describe, versions, a read-only ask run (stream rules, success, exit 0) and an invalid input (exit 2); `--task`, cancel and oversize-line checks are left out until a CLI declares them.
- [x] Red: `tests/io_conformance.rs` failed to compile before `cli_io::conformance` existed.
- [x] Task: `src/cli_io/conformance.rs` and `agentconductor io conformance <exe>`; manual chapter 2.9 (EN/KO) and the command table row; protocol doc §11; CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite, the Python and node tests.
- [ ] Verify (Windows): CI (the conformance tests are Unix-only because they use shell scripts).
- [ ] Complete: merge into `main` after #217 (stacked); then the v0.1.40 release.

### #221 Quiet idle-poll timeouts and pause deadlines while hidden

- [x] Plan: issue branch `221-idle-workspace-timeout-toast` from current `main`; trace R-184 → BG-139 → SF-172 → UC-175 → FR-176/NFR-75 → QAS-182 → DDR-39 → DD-196.
- [x] Red: `tests/idle_poll_timeout_runtime.cjs` and `tests/test_idle_poll_timeout.py` fail before the bridge pauses request deadlines while hidden.
- [x] Task: mark scheduled and visibility-resume workspace/room polls as background; suppress only their timeout toasts; pause visible-time deadlines in both request bridges and restart materially late timer callbacks without retrying the request.
- [x] Verify: deterministic timer regression covers startup and room deadlines, long hidden intervals, late timer restart, listener cleanup, background-poll silence, and visible errors on explicit refresh.
- [x] Verify: the full Python suite passes 39 tests, focused Node regression passes, both UI scripts pass `node --check`, `git diff --check` passes, and Cargo `public_docs` + `source_layout` pass 4 tests.
- [ ] Task: commit and push the issue branch; open draft PR with `Fixes #221`.
- [ ] Complete: merge the verified issue PR into `main`, then port the behavior and native Rust regression coverage to the Rust migration branch.

### Chat button icon — GitHub #229
Trace: amends R-161 (see docs/README.md, requirement areas).

- [x] Plan: user request 2026-10-28: the coordinator chat is a conversation now, so the "?" button should look like a chatbot. An inline SVG (bubble with two eyes and an antenna, `currentColor`) keeps the theme color and needs no emoji font.
- [x] Red: `the_chat_button_is_a_chatbot_icon_not_a_question_mark` in `tests/chat_ui.rs` failed before the change.
- [x] Task: `src/ui/startup.html`; README and manual wording (EN/KO, HTML regenerated); CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, unsafe gate, Rust suite (710 passed), Python, node. Not verified: how the icon looks in the real window (drawn at 96 px and 16 px in a preview only).
- [ ] Verify (Windows): CI.
- [ ] Complete: merge, then the next release. The native UI (Codex track, #9) keeps its own button.

### #221 Follow-up diagnostics and quiet retries
Trace: amends R-184 (see docs/README.md, requirement areas).

- [x] Task: report page-side timeout duration to the local diagnostics log, and show a transport timeout only after three consecutive misses on scheduled background polls. Explicit refresh and non-timeout errors remain visible immediately.
- [x] Verify: `tests/poll_failure_runtime.cjs` covers retry threshold, reset after success, immediate non-timeout errors, and timeout diagnostics from both UI entrypoints.
- [x] Verify: exact workflow `40684867733` passed macOS and Windows platform validation and both native-package jobs. Client timeout log review and Rust UI parity remain open in the related follow-up.

### The deleted default workspace comes back — GitHub #226

- [x] Plan: user report 2026-10-28 (v0.1.38): the deleted workspace is back after updating; it was the default one, which the launch path always opened (and recreated). R-185 → DD-197: open the last used saved workspace; an unused placeholder is never listed and the page asks for the first workspace name (user clarification the same day: with no workspace the app asks to add one, so no default "desktop" should exist). The native probe window keeps its launch rule (Codex track, #9).
- [x] Red: `tests/launch_workspace.rs` did not compile before `workspaces::launch_root` existed.
- [x] Task: `ui::workspaces::launch_root`, `is_blank`, blank workspaces left out of the menu/saved list, `workspace_blank` in the snapshot, placeholder retired by `create_workspace`; the page's required first-workspace dialog (`tests/first_workspace_runtime.cjs`); the `agentconductor` launch command uses `launch_root`; manual (EN/KO) and CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, the unsafe-comment gate, the Rust suite, Python and node tests. Not verified: a real relaunch of the packaged app.
- [ ] Verify (Windows): CI (the new test is Unix-only).
- [ ] Complete: merge, then the next release.

### Standard prompt form and reply check — GitHub #235
- [x] Verified 2026-11-03 (GitHub #349): implemented in `src/prompt_form.rs`; `tests/prompt_form.rs`, `tests/coordinator_format_retry.rs`.

- [x] Plan: user request 2026-10-29: CLIs (also in-house ones) cannot be changed and no sample output exists, so the application fixes the prompt layout and checks the reply itself. Chat, planning and the optimizer already use Document/Task/Format (#211); the reviewer, the worker and the MCP prompts do not. Chain R-186 → DD-198.
- [ ] Red: `tests/prompt_form.rs` (assemble order and once-only blocks, untrusted heading neutralized, reviewer and worker layout, `Owned paths:` kept) and `tests/coordinator_format_retry.rs` (second attempt after a malformed reply).
- [ ] Task: `src/prompt_form.rs`; `workflow/review.rs` and `workflow/execution/worker.rs` use it; one bounded format retry in `coordinator::run_json_within`; manual 2.9 rewritten for CLIs that cannot be changed (example path fixed); CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, unsafe gate, Rust suite, Python, node. Windows: CI.
- [ ] Complete: merge; release only on request. MCP select/preview prompts and the orchestrator prompt are a follow-up if the first change is accepted.

### Chat knows the workspace and the latest run — GitHub #243

- [x] Plan: user report 2026-10-29: the coordinator cannot read project documents and does not know the run results. R-188 → DD-200. Checked with real Claude and Codex: project files are readable; the prompt lacked the plan and results and the run folder is outside the project.
- [x] Red: `tests/chat_context.rs` did not compile before `chat_context` and `build_prompt_in` existed.
- [x] Task: `src/chat_context.rs`, `chat::build_prompt_in`/`ask_in`, `commands/chat.rs`; manual EN/KO and CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, unsafe gate, Rust suite, Python, node. Windows: CI. Not verified: a real coordinator answering with the new section; Codex read-only on Windows.
- [ ] Complete: merge; release only on request.
### Chat send whose outcome is unknown — GitHub #241

- [x] Plan: user report 2026-10-29: chat timed out, the text went back into the input, a snapshot also timed out, and much later the answer arrived while the same text was still in the input. R-187 → DD-199: keep the message pending while the stored conversation cannot be read, decide when it can.
- [x] Red: a case in `tests/chat_runtime.cjs` (timeout + failing history, then accepted / not accepted) failed before the change.
- [x] Task: `src/ui/chat.js`; CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, unsafe gate, Rust suite, Python, node. Windows: CI. Not verified: a real stalled application.
- [ ] Complete: merge; release only on request. Related: Codex PR #240 shortens the stall (#234) and does not change this rollback.

### Fenced JSON after an unfinished draft — GitHub #247

- [x] Plan: user report: `json_reply` skipped the complete second block when an unfinished fenced draft came first, and the 64 KiB reply limit is too small. R-189 → DD-201: advance past the opening marker only; limit 256 KiB.
- [x] Red: `tests/coordinator_document.rs` (draft then valid, two valid, malformed only, size limits).
- [x] Task: `src/coordinator/document.rs`; CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, unsafe gate, Rust suite, Python, node. Windows: CI.
- [ ] Complete: merge; release only on request.

### Empty task paths in planning — GitHub #251

- [x] Plan: user report: verification tasks with `paths: []` failed planning with one combined message, the schema allowed it, and no retry covered it. R-190 → DD-202.
- [x] Red: `a_rejected_task_is_named_with_its_field` (tests/plan.rs), `a_task_must_own_a_path_and_name_a_test_command` (tests/planning_schema.rs), `retries_phase_scopes_once_after_a_task_has_no_path`.
- [x] Task: `src/plan.rs`, `src/planner.rs`, `src/planner/schema.rs`, `src/planner/prompt.rs`; CHANGELOG.
- [x] Verify (macOS): fmt, clippy, unsafe gate, Rust suite, Python, node. Windows: CI. Not verified: a real coordinator that returns empty paths.
- [ ] Complete: merge; release only on request.

### Non-blocking state revision and snapshot — GitHub #234

- [x] Plan: user data 2026-10-30: `snapshot` and `quota` take over 15 s on a PC where one Git call takes 2.5 s, and the chat waits behind them on the settings lock. R-191 → DD-203: no Git process on the request path, the snapshot answer built outside the lock, slow steps logged.
- [x] Red: `tests/git_head.rs` and `tests/snapshot_without_git.rs` (fails on the old revision code with `git` unreachable); the step line in `src/ui/diagnostics.rs`.
- [x] Task: `src/git_head.rs`, `src/ui/setup/revision.rs`, `src/ui/setup/dispatch.rs`, `src/ui/setup.rs`, `src/ui/diagnostics.rs`; manuals EN/KO; CHANGELOG.
- [x] Verify (macOS): fmt, clippy, unsafe gate, Rust suite, Python, node. Windows: CI. Not verified: the user's PC after the change; a snapshot that is slow for another reason (the step log will say which).
- [ ] Complete: merge; release only on request. Related: Codex PR #239 changes the same files for the Rust UI.

### Coordinator chat during planning — GitHub #261

- [x] Plan: user report 2026-10-30 (v0.1.45): the chat during plan review showed only the toast "startup operation still running", rolled the message back, and learned nothing. R-192 → DD-204: chat in its own slot, a Running work section in the prompt, a rejected send shown in the conversation.
- [x] Red: `tests/chat_slot.rs` (refused with "startup operation still running" before), `tests/chat_running.rs`, `tests/chat_runtime.cjs` (chat_job and the error turn).
- [x] Task: `src/ui/setup/*` (chat slot, snapshot), `src/chat_context.rs`, `src/commands/chat.rs`, `src/ui/chat.js`, `src/ui/startup.js` (1 s polling while a chat runs), `src/ui/cache.rs`; manuals EN/KO; CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, unsafe gate, Rust suite, Python, node. Windows: CI. Not verified: a real planner and coordinator on the user's PC.
- [ ] Complete: merge; release only on request. Related: Codex's Rust chat (#189) must read `chat_job`.

### Task facts line layout — GitHub #262
- [x] Verified 2026-11-03 (GitHub #349): `tests/task_profile_layout.rs` exists and passes.

- [x] Plan: user report 2026-10-30 (v0.1.45): the task type / effort line of a task in the plan review is a one-character-wide column. R-193 → DD-205: place it explicitly in the summary grid.
- [ ] Red: `tests/task_profile_layout.rs`.
- [ ] Task: `src/ui/startup.css`; CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, Rust suite, a browser check of the real stylesheet. Windows: CI.
- [ ] Complete: merge; release only on request.

### Coordinator Activity tab status board — GitHub #267

- [x] Plan: user report 2026-10-30: the coordinator Activity tab repeats `AgentConductor run=… phase=running completed=0 failed=0`; a dashboard is wanted. R-194 → DD-206: a status board, and the `workflow` rows left out of the drawn history, in the page only.
- [x] Red: `tests/coordinator_board.cjs` (the helpers did not exist).
- [x] Task: `src/ui/room.js`, `src/ui/room.css`, `src/ui/messages/*.json`; CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, Rust suite, Python, node, a browser check of the real room page if feasible. Windows: CI.
- [ ] Complete: merge; release only on request. The Rust UI has its own room (Codex, out of quota): not changed.

### Phase hand-over stuck in "starting" — GitHub #269

- [x] Plan: user report 2026-10-30: after phase 1 (and phase 2) the workspace keeps "starting agent execution" with every button disabled until the app restarts. R-195 → DD-207: the page's `startPending` mark has no owner for its end when the report is not visible at the first poll.
- [x] Red: `tests/start_pending_runtime.cjs`.
- [x] Task: `src/ui/startup.js` (`startEnded`, `enter`, poll); CHANGELOG.
- [ ] Verify (macOS): fmt, clippy, Rust suite, Python, node. Windows: CI. Not verified: the user's slow PC; a real multi-phase run.
- [ ] Complete: merge and release on the user's request (given 2026-10-30).

### Progress on every step of the JS pages — GitHub #273

- [x] Plan: user request 2026-10-31: steps look frozen during planning and execution. Code analysis plus a simulator of the native bridge (page assembled as in `document.rs`, scenario snapshots) found: start never sent (wrong element id since #38); planning progress only on the Review tab; frozen text while the app is slow; start without elapsed time, lost after reopening, failure only in a toast; optimize lost after reopening; model discovery not shown; pending tasks without a reason; silent running tasks only visible when selected; integration verification shown as "agents are working"; no sign of a stop in progress or of a dead run process; UI actions without elapsed time. R-196 → DD-208.
- [x] Red: `tests/progress_runtime.cjs` (helpers missing), `tests/run_progress_snapshot.rs` (fields missing), the started time in `tests/coordinator_request.rs`; `tests/start_feedback_runtime.cjs` was already red and unrun.
- [x] Task: `src/ui/startup.js`, `src/ui/startup.html`, `src/ui/startup.css`, `src/ui/room.js`, `src/ui/room.css`, `src/ui/optimize.js`, `src/ui/i18n.js`, messages; `src/ui/controller.rs`, `src/briefing.rs`, `src/workflow/scheduler.rs` (`runner.pid`), `src/workflow/scheduler/finalize.rs`; `tests/node_runtime.rs` runs every `tests/*.cjs` (13 had no runner); `tests/ui_sim` (the simulator); CHANGELOG. The run lease's PID was not usable for liveness: the availability watcher takes the lease and writes its own PID, so the scheduler records `runner.pid`.
- [ ] Verify (macOS): gates, simulator replay of every case (done: start sent, progress on other tabs, counting while the bridge hangs, start after reopening and its failure, optimize after reopening, model query, pending reasons, silent rows, verification step, lost runner, stopping, action time, room staleness). Also replayed over the real dispatcher with `tests/ui_live_bridge.rs` (ignored test serving the real page; real plan job with a stalling coordinator, real start, run with mock agents, verification, a killed run process, a stop, and a paused app): every line above appeared as expected. The same scenario with real button clicks also ran in a visible WKWebView (the native app's engine) over the live bridge: all lines appeared, and the same check on `origin/main` reproduced the start defect (`TypeError: null is not an object (evaluating 'node.nodeType')`, no run opened). Windows: CI. Not verified: the user's machine.
- [ ] Complete: merge and release only on request.

### Manual header version and screenshots — GitHub #277

- [x] Plan: user report 2026-10-31: the manual says 0.1.30 and the captures are old (v0.1.21). R-197 → DD-209.
- [x] Red: `tests/manual_renderer.rs` header test.
- [x] Task: header 0.1.49 (EN/KO), rendered HTML, six captures recaptured with `tests/ui_live_bridge.rs` demo mode in WKWebView, unused `ui-manual-current.png` removed; CHANGELOG.
- [ ] Verify: manual tests, CI of the release PR.
- [ ] Complete: shipped with v0.1.49.

### Progress of chat, goal rewrite, MCP lookup and app update — GitHub #279

- [x] Plan: second pass of the user request of 2026-10-31. Replaying the remaining waits in `tests/ui_sim` on `main` found: a reopened chat counted from the reopening (120 s shown as 6 s) and stopped counting without a sign while the app was silent; the rewrite status did the same; the MCP dialog, tool discovery and source line had no time at all; the update dialog had none while checking or installing. A replay in a visible WKWebView also found that a typed `jira:KEY` left the source preview disabled and the source line empty until the next refresh (up to 5 s), because the suggestions answer did not redraw them (also on `main`). R-198 → DD-210.
- [x] Red: `tests/chat_runtime.cjs`, `tests/optimize_runtime.cjs`, `tests/mcp_bindings_runtime.cjs`, `tests/progress_runtime.cjs`.
- [x] Task: `src/ui/i18n.js` (`AC_ELAPSED`), `src/ui/chat.js`, `src/ui/optimize.js`, `src/ui/mcp.js`, `src/ui/mcp.html`, `src/ui/startup.js`; CHANGELOG.
- [x] Verify (macOS): node, Rust and Python tests; simulator replay of the four cases after the change (chat 2:06 after reopening and the silence after 9 s, rewrite, MCP dialog and source line, update checking and installing), and the same cases in a visible WKWebView (WebKit), where `main` shows the rewrite frozen at 0:31 and the preview disabled for 4 s.
- [ ] Complete: merge and release only on request.

### A waiting sign for every request — GitHub #285

- [x] Plan: third pass of the user request of 2026-10-31, done as a complete list instead of a sample. Every request kind of the pages was extracted from the sources and classified (checklist below). Simulator replays with the reply held for 4 s on v0.1.50: messenger test, delete workspace, switch workspace and the team briefing showed no sign. R-199 → DD-211.
- [x] Red: `tests/request_wait_runtime.cjs`; the idle-silence case in `tests/progress_runtime.cjs`.
- [x] Task: `src/ui/i18n.js` (`AC_WAIT`, 6 s silence), `src/ui/startup.js`, `src/ui/room.js`, messages; `tests/idle_poll_timeout_runtime.cjs` follows the new `request` signature; CHANGELOG.
- [x] Verify (macOS): node, Python and Rust tests; simulator replays of the five presses (button marked, line counting within 2 s, back to normal after the reply) and 16 s of an idle page without a silence line.
- [ ] Complete: merge and release only on request.

Checklist of what the operator sees, by request (after #273, #279 and #285):

| Requests | Where the wait is shown |
|---|---|
| Planning (`prepare`, `plan` job) | Review box and strip under the step tabs: elapsed, coordinator output age, silence; failure box |
| Run start (`start` job) | Run box and strip: elapsed from the job start, also after reopening; failure kept under the button |
| Run execution (room snapshot) | Banner progress, per task status and last output age, pending reasons, verification step, stopping, lost runner, silence on the connection line |
| Room actions (`approve`, `merge`, `recover`, `resume`, `revise`, `stop`, `schedule`, `reassign`, `model`, `coordinator_request`, `scope_recovery`, `reject`) | Pressed button, waiting line after 1 s, then the action job's elapsed time in the banner |
| Chat (`chat` job) | Working line in the panel, elapsed from the job start, silence |
| Goal rewrite (`optimize` job) | Status beside the button, elapsed, silence |
| MCP (`mcp_preview`, `mcp_discover` jobs) | Review dialog, tool list and source line: elapsed, silence |
| Model and quota queries (`catalog`, `quota`) | Busy Models/refresh buttons and a querying or queued fact |
| App update (`check_update`, `apply_update`) | Update dialog title and state with elapsed time |
| Every other direct request (workspace create/open/switch/delete/forget, settings import/export, cache preview/clear, messenger test, plan rules, baseline, briefing, evidence, scope review, undo) | Pressed button; after 1 s the status or connection line names it with its time |
| Refreshes (`snapshot`, `task`, `coordinator`, `chat_history`, `workspaces`, suggestions, update polling, `quota`) | Not shown as a wait; their absence shows as silence after 6 s |

### Release checks for the user-facing docs — GitHub #290

- [x] Plan: user request 2026-11-01 after the manual header stayed at 0.1.30 for 19 releases and the screenshots showed v0.1.21 (#277). R-200 → DD-212.
- [x] Red: `tests/release_docs.rs` (a stale README version, an unused capture and a release workflow without the check fail), `tests/test_screenshot_freshness.py` (the script did not exist).
- [x] Task: `tests/release_docs.rs`, `scripts/check_screenshots.py`, the `screenshots` job in `.github/workflows/release.yml`, `docs/assets/screenshots-current.txt`.
- [x] Verify (macOS): the new tests, the script on this repository (it flagged the v0.1.50 change of `src/ui/mcp.html` until the confirmation file was committed), full test suite.
- [ ] Complete: merge and release only on request. Releases run `python3 scripts/check_screenshots.py` before tagging, because the release workflow runs it only after the tag exists.

### Claude usage query is cut off after 20 s on a slow machine — GitHub #297

- [x] Plan: user report 2026-11-01: the company machine needs more than 20 s for the quota query (related to #295, the card shows only "—"). Both Claude collectors shared a literal 20 s limit for start, trust screen, prompt and `/usage`; the run screen showed nothing while a quota job ran (the banner leaves quota jobs out and the button was only disabled). R-201 → DD-213. Numbered after R-200 of #290, which is not merged yet.
- [x] Red: `tests/claude_wait.rs` (`query_claude_within`, `CLAUDE_WAIT` missing; a fixture CLI delayed by `AC_QUOTA_DELAY_MS`), `tests/progress_runtime.cjs` (`quotaText`, `quotaRunning`, `quotaWait` missing).
- [x] Task: `src/quota/terminal.rs` (`CLAUDE_WAIT`, `query_claude_within`, the timeout names its limit), `src/quota/terminal/windows.rs`, `src/quota.rs`, `src/ui/startup.js`, `src/ui/room.js`, messages; fixture delay in `tests/support/terminal_quota_agent.rs`; CHANGELOG.
- [x] Verify (macOS): tests below; simulator replay of a running `quota` job on the card (counting, only the queried agent, stays correct while the app is silent) and in the run screen (busy button, counting source line, normal again after). The Windows collector was not compiled here (no Windows target); Windows CI compiles it and runs the same fixture test.
- [ ] Complete: merge and release only on request. The company's real duration is still unknown; with this change the card shows it.

### Request kind guard — GitHub #301

- [x] Plan: the stop-hook review of the goal of 2026-10-31 pointed out that the coverage checklist (#285) is an assertion; each pass found new gaps by hand. R-202 → DD-214. Numbered after R-200 (#290) and R-201 (#297), both still open; the appended sections need a trivial conflict resolution when they merge.
- [x] Red: a request kind added to a page script and a direct kind added to the quiet list both fail the new test (checked by temporarily editing the sources).
- [x] Task: `tests/request_kinds_runtime.cjs` (76 kinds: 7 refresh, 21 job, 47 direct); no product code changes.
- [x] Verify (macOS): the node test, `node_runtime`, `source_layout`.
- [ ] Complete: merge and release only on request (test only, nothing to release).

### Claude usage screen not understood — GitHub #295

- [x] Plan: the company report is `Claude quota response timed out after /usage` on one PC while another PC shows usage. `/usage` was sent, so the start and trust screens worked; the collectors ignored every parse error and reported only the timeout. Related to R-201 / DD-213 (the wait), no new requirement.
- [x] Red: `tests/claude_prompt.rs` (`$1,351.23 / $5,000.00 spent` and cursor-forward spacing fail; malformed groupings stay rejected), `tests/claude_wait.rs` (a read but rejected screen is named in the timeout; fixture `AC_QUOTA_ENTERPRISE=zero`).
- [x] Task: `src/quota/terminal.rs` (`thousands`, `plain` turns cursor-forward into spaces, `quota_timeout(.., unread)`), `src/quota/terminal/windows.rs` (same last-reason tracking); CHANGELOG.
- [x] Verify (macOS): tests above, `claude_usage`, `source_layout`, clippy. The Windows collector is compiled and tested by Windows CI.
- [ ] Complete: whether the company PC's screen is covered is unknown until it reports; the next failure now carries the reason. Merge and release only on request.

### Claude usage wait of three minutes — GitHub #315

- [x] Plan: a user reported usage queries that take longer than the 60 s set in #297 (DD-213 said to revisit then). R-201 / DD-213 stand; only the constant changes, no per-profile setting (custom quota commands already allow up to 300 s).
- [x] Red: `tests/claude_wait.rs` (`the_default_limit_is_three_minutes_for_both_collectors`).
- [x] Task: `src/quota/terminal.rs` (`CLAUDE_WAIT` 180 s); CHANGELOG.
- [x] Verify (macOS): `claude_wait`, `claude_prompt`, `source_layout`, clippy.
- [ ] Complete: merge and release only on request.

### Signed-out or expired login — GitHub #317

- [x] Plan: #295 was an expired Claude login shown only as "timed out after /usage". R-201 stands; a never-signed-in CLI and an expired login are one case for Claude and Codex (user, 2026-11-02). Claude: `claude_blocker` recognises the signed-out screens (`Not logged in`, `Please run /login`, `Select login method`, `OAuth token has expired`) and stops at once. Codex: `codex_rate_limit_error` maps the app-server "authentication required", 401/unauthorized and token errors to the same sign-in message; the API-key message is kept. The exact screens/messages were not available from a signed-out PC, so the phrases follow the CLIs' known wording and are widened when a real one differs.
- [x] Red: `tests/claude_usage.rs` (two tests), `tests/claude_wait.rs` (`signed_out` fixture case ends within seconds).
- [x] Task: `src/quota/terminal.rs`, `src/quota/query.rs`, `src/quota.rs`; CHANGELOG.
- [x] Verify (macOS): full suite (762 passed), clippy.
- [x] Complete: release requested by the user.

### Agent cards without the usage-query text — GitHub #321
Trace: amends R-201 (see docs/README.md, requirement areas).

- [x] Plan: the card fact "Querying usage… m:ss" added with #297 is dropped at the user's request (2026-11-02): the refresh icon already marks a running query and the company PC now shows usage. Only the cards change; the run screen keeps its source line and busy refresh button.
- [x] Red: `tests/progress_runtime.cjs` (cards contain no `AC_QUOTA_WAIT`/`quotaAgent`).
- [x] Task: `src/ui/startup.js`, `src/ui/i18n.js` (`AC_QUOTA_WAIT` loses its agent argument); CHANGELOG.
- [x] Verify (macOS): full suite.
- [ ] Complete: merge and release only on request.

### Coordinator chat on the run screen, coordinator badge and model — GitHub #325

- [x] Plan: (1) the chat button sits in the shared header but its panel was inside the workspace screen, which is hidden on the run screen — the panel moves to the page body and a pending answer is followed by a 2 s snapshot while the run screen is shown. (2) `read_only_args` still refuses a coordinator that is neither verified nor full access with the pinned template (DD-131 unchanged), but names the agent, its permission and the remedy. (3) the agent card of the workspace coordinator carries a "Coordinator" fact; the list stamp includes `draft.coordinator`, so another workspace or selector change redraws it. (4) `AgentProfile.coordinator_model` (omitted = CLI default) is passed to the coordinator invocation through the one choke point `read_only_args`/`planning_args`, validated against the observed catalog; the verified Codex template is compared without the model.
- [x] Red: `tests/coordinator.rs` (refusal text; model passed and validated), `tests/progress_runtime.cjs` (panel outside the workspace screen, chat polling, badge and redraw, selector).
- [x] Task: `src/coordinator.rs`, `src/plan/profile.rs`, `src/ui/startup.{html,js}`, `src/ui/chat.js`, messages; CHANGELOG.
- [x] Verify (macOS): live page checked (panel opens on the run screen, badge, selector); full suite.
- [ ] Complete: merge and release only on request.
### Integration failure shows both streams — GitHub #323
Trace: amends R-110 (see docs/README.md, requirement areas).

- [x] Plan: `public_report` picked the first non-empty stream (stderr first) and the room cut it to its first 4 or 12 lines, so a stderr warning hid the stdout failure. The pass/fail decision is unchanged (exit code and timeout). `ui::failure_output::failure_output` gives each stream its own last 8 lines with an "earlier lines" count, labels them only when both exist, and puts stdout last; full logs stay in the evidence tab. Reported on a corporate Windows build.
- [x] Red: `tests/failure_output.rs` (three tests), `tests/progress_runtime.cjs` (banner and feedback are not cut to the first lines).
- [x] Task: `src/ui/failure_output.rs`, `src/ui.rs`, `src/ui/room.js`; CHANGELOG.
- [x] Verify (macOS): full suite (765 passed), clippy.
- [ ] Complete: merge and release only on request. The Rust line (PR #22) has its own port.

### Custom CLI coordinator chat — GitHub #326

- [x] Plan: a custom CLI (`operator_auto_approve`) could plan through the `planning_args` fallback but chat needs `read_only_args`, which only trusts verified templates (DD-131). The app cannot verify a custom CLI, so `AgentProfile.read_only_args` lets the operator declare how it runs without writing; `read_only_args()` uses them (never the normal arguments, never an empty list) and the enforcement stays: no declaration, no chat. The snapshot carries `chat_blockers` (agent → reason) so the settings warn under the coordinator selector when such an agent is chosen, instead of failing when the first question is sent. Stacked on #325 (same refusal text and selector).
- [x] Red: `tests/coordinator.rs` (declared arguments, refusals), `tests/coordinator_chat_check.rs` (snapshot blockers), `tests/progress_runtime.cjs` (form field, note, messages).
- [x] Task: `src/plan/profile.rs`, `src/coordinator.rs`, `src/ui/setup/snapshot.rs`, `src/ui/startup.{html,js}`, messages; CHANGELOG.
- [x] Verify (macOS): full suite (768 passed), clippy.
- [ ] Complete: merge and release only on request.

### Korean text for the coordinator refusal — GitHub #333
Trace: amends R-70 (see docs/README.md, requirement areas).

- [x] Plan: the two refusal texts of `coordinator::read_only_args` (#325, #326) were built with `format!` and so were English in the Korean interface. They are catalog messages (`native.coordinator_not_read_only`, `native.coordinator_bad_read_only_args`) rendered in the machine's language; tests read each catalog directly because the language is a machine setting.
- [x] Red/Verify: `tests/coordinator.rs` (both catalogs, Korean has Hangul and the same placeholders), full suite.
- [ ] Complete: released with #331 as v0.1.56.
### Update blocker names the work and tells it from a failed check — GitHub #331
Trace: amends R-126 (see docs/README.md, requirement areas).

- [x] Plan: `Room::ensure_update_idle` turned every error of the startup check, the run job and the runs of every workspace into "Finish or stop running work", so a finished run still marked `running`, a background usage query and an unreadable job record all looked the same. `ui::update_guard` now collects `Blocker::Active` (workspace, kind, elapsed) and `Blocker::Unknown` (what, error); a run blocks only while its coordinator holds `coordinator.lock` (the kernel releases it when the coordinator is gone), a retained startup job only while its process is present. The text lists running work first with how to wait or stop, then failed checks as not running work; it keeps its line breaks in the notice. Update itself is unchanged: it starts once no blocker is left.
- [x] Red: `tests/update_blockers.rs` (message, failed check, stale versus live run), `tests/progress_runtime.cjs` (notice line breaks).
- [x] Task: `src/ui/update_guard.rs`, `src/ui/setup/update_blockers.rs`, `src/ui/update.rs`, messages, `startup.css`; CHANGELOG.
- [x] Verify (macOS): full suite, Python tests, clippy.
- [ ] Complete: merge and release only on request. Elapsed time is not known for a run's blocker on every platform (creation time of the run folder is used when the file system has it).

### Codex planning schema and the hidden API error — GitHub #337
Trace: amends R-146 (see docs/README.md, requirement areas).

- [x] Plan: `planner::schema::for_plan` removed `execution_options` and `task_type` from `required`, and `execution_options` was a free-form map; Codex Structured Outputs (strict) rejects both with `invalid_json_schema: Missing 'task_type'`. Every object now lists all its properties as required and is closed: `execution_options` is `{effort: string|null}` (the one option the application applies) and `task_type` is a typed nullable enum. `Task` reads null option values as absent. `coordinator::failure` shows stderr and stdout together through `failure_output` (#323) instead of stderr alone, since Codex logs skill-loading errors on stderr and the rejection as a stdout event.
- [x] Red/Verify: `tests/planning_schema.rs` (strict-shape walk over flat/phased/role variants, null options read as a task), `tests/planning_failure_detail.rs` (both streams), full suite.
- [x] Complete: released in v0.1.57.

### Custom CLI permission denials and invalid output — GitHub #341
Trace: amends R-183 (see docs/README.md, requirement areas).

- [x] Plan: a custom CLI that denies tools in non-interactive mode surfaced as `invalid JSONL at offset N` (the observer stopped at the first text line and dropped what the CLI printed) or as a success (a denial tool event with a zero exit and a result). `Decoder` now quotes the offending line (bounded); `progress::observe` and the worker add the end of stdout and stderr, labeled apart (`coordinator::output_excerpt`, `failure_output`). Profile settings (custom only, rejected with acio): `on_invalid_json` (`fail` default, `text` = progress text; refusal-looking text becomes an error "check the CLI configuration"; success still needs a result event and exit 0) and `denial_condition` (`EventKind::Denied`, reported by the worker as "permission denied: tool …: …"). `AgentProfile::configuration_hint` flags `operator_auto_approve` without any event mapping, error or denial condition; the snapshot carries `config_hints` and the agent card shows a "Check configuration" badge. Not done: a separate task status for denial (the status stays `failed`), the `{prompt}` placeholder.
- [x] Red/Verify: `tests/custom_cli_denials.rs` (decoder, validation, hint, and three end-to-end runs with a script as the CLI), `tests/coordinator_chat_check.rs` (snapshot hint), `tests/progress_runtime.cjs`, full suite.
- [x] Complete (items 1, 2 and 4): released in v0.1.58.
- [x] Item 3 (issue reopened 2026-11-03): a matched denial is the task state `permission_denied`; dependents and the run are blocked, no coordinator repair, Resume retries. `tests/custom_cli_denials.rs`, `tests/permission_denied_status_runtime.cjs`.

### Architecture trace consolidation and implementation verification — GitHub #349
Trace: amends R-13 (requirements trace to tests); rules in docs/README.md, record in docs/14.

- [x] Plan: the trace documents had one identifier chain with two meanings, four sections titled by their DD name, a goal defined twice, cited but undefined DD/DDR identifiers, amendments split from their entries, requirements changed by later ones without a status, issue fixes with no trace, and a README index frozen at R-59.
- [x] Task: renumber the second chain (R-209 … DD-221), restore headings, merge duplicates and stray amendments, add `Status:` lines to requirements, use cases and QAS, trace every issue unit, rebuild the README index and matrix by area; `tests/architecture_trace.rs` enforces the rules (mutation run: four of six tests fail on injected faults); `tests/agent_master_list.rs` covers R-101, `tests/agent_order_runtime.cjs` R-102 and `tests/run_phase_title_runtime.cjs` R-114.
- [x] Verify (macOS): full suite; docs/14 lists requirement evidence and the gaps (R-118 not implemented — since done with #377, R-120 partly, R-151 on the Rust line, R-183 open item from #341).
- [ ] Complete: merge only on request.

### Anchored choice standard — GitHub #409
Trace: amends R-210 / DD-222.

- [x] Plan: audit existing native select sources, role rules, catalog checks and inherited fallback execution before editing; preserve native state/events behind one shared anchored surface.
- [x] Task (shared surface): isolated anchored_select JS/CSS plus native-document/simulator includes; native values/change events retained.
- [x] Task (fallback backend): reviewed Task/Role policy overrides, explicit none, isolated defaults, transfer/pending-edit handling and rename/removal references.
- [x] Task (role/model UI unit): isolated role module, Agent/model resets, inherited/default choices and asynchronous operator model catalog registration; saved missing primaries and token collisions covered.
- [x] Verify (implementation unit): 168 real simulator checks (88 shared + 80 role), 32 tests across ten local Rust suites, focused Clippy; 27 registered parity entries pass, including 20 choice atoms in light/dark at 840/1280. New field/list/form/arrow crops differ 0%; disabled models 0.07–0.26%. Existing avatar exception remains #410.
- [ ] Completed: commit/push verified implementation and PR; design-owner intentional planning-row exception documented. Separate milestone acceptance continues in #429 (Goal confirmation/seeding) and #430 (inspector/manual paths); native Windows packages remain #420. Main contains the #417 parity runner and #414/#416/#418 backends.

### Quota indicator backend — GitHub #404
Trace: R-212 / DD-224.

- [x] Plan: audit cached quota View, budget and existing localized label contracts.
- [x] Task: additive native quota_indicators shared by startup and run snapshots; UI contract posted in #404.
- [x] Verify: missing projection failed first; 47 tests across eight local suites passed, then final consistency changes passed 22 tests across three suites. Actual startup/run snapshots return identical cached indicators; no CLI starts. Formatting/Clippy/whitespace checked.
- [ ] Completed: commit/push backend, Claude wires UI; release remains gated by explicit user request.

### Goal row backend actions — GitHub #402
Trace: R-211 / DD-223.

- [x] Plan: audit existing Goal registry, run bindings, owned stop paths and read-only result gaps.
- [x] Task: native result/folder/delete requests and explicit UI contract (issue comment).
- [x] Verify: Red (missing requests, then missing result evidence) → Green; 33 tests in eight final local suites (existing phase-flow/navigation suites also passed in the preceding run), including ownership, context preservation, stop/retry, stale confirmation, last-Goal removal and snapshots during deletion. Formatting and focused Clippy checked.
- [ ] Completed: commit/push; Claude integrates UI; merge and close only after full acceptance.

### Workspace/Goal model audit — GitHub #411
Trace: R-213 / DD-225.

- [x] Plan: audit stable naming, optional worktrees/non-Git folder support, New Goal retention and next-phase continuation before changing code.
- [x] Task: exclusive Goal root reservation refuses folder/file/link collisions; automatic naming skips dangling links; request shapes unchanged.
- [x] Verify: Red reproduced directory/link adoption → Green: 24 tests across seven local suites, including collision/context/display edits, plain-folder planning/approved merge and phase continuation; fmt/Clippy/whitespace pass.
- [ ] Completed: commit/push backend audit and correction; Claude verifies UI-only dialog/step continuity; full issue remains open until acceptance.

### One size scale from the approved mock — GitHub #432
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Plan: measure the mock and the app (headless Chrome), record a strict text-size scale and control heights in `visual-spec.md`.
- [x] Task: size, weight, colour and padding of the titlebar, rail, step tabs, step card and Room controls follow the mock; controls inherit the page size; no 15/19/20/22/26px text.
- [x] Verify: `tests/design_parity/typography.cjs` (22 element entries plus a no-off-scale assertion for 7 screen states) passes in light and dark; Rust parity, node_runtime, interface_theme, source_layout suites pass.
- [ ] Completed: PR merged after the stack #422/#423; remaining mock sections (config section heads, titlebar item order) are in #427.

- [x] Step footer (GitHub #427, part 1): "Discard changes" leaves the titlebar and follows the open step into its footer row, beside the primary action, with the mock's explanatory note; parity entries `type-discard-button` and `discard-follows-step`.
- [x] Narrow windows (GitHub #427, part 2): the left rail stays beside the content and is 190px below 600px (the old stacked layout below 700px is gone); parity assertions at 1280/840/560px. The mock captures `images/*.png` were re-rendered after the step 6 caption change (`verify-and-capture.py`: 58 captures, 28 contrast pairs).
- [x] Agent avatar status (GitHub #410): `src/ui/agent_status.js` (`window.acAgentStatus`) gives each agent card's avatar the strongest state of its tasks (green running/completed, yellow waiting, red failure, a pulse only while running, an attention marker for waiting/failure; neutral otherwise); fed by the Room snapshot, re-stamped when cards rebuild; `tests/agent_status_runtime.cjs`; the `agent-avatar` parity entry now matches the mock at 0.00% differing pixels (the 0.25 allowance is gone).

### Quota ring and popup — GitHub #426
Trace: R-212 / DD-224 (backend contract), R-210 / DD-222 (layout).

- [x] Plan: consume `quota_indicators[agent]` (rings, windows, budgets, status, error) without new requests, timers or provider queries; refresh uses the existing quota request.
- [x] Task: `src/ui/quota_ring.js` (`window.acQuotaRing`) draws the two-ring 30px icon (27px graphic) and one shared popup (windows/budgets with the ring colours, reset text, observation time, unsupported/stale/error text, retry); the card's text badge and ↻ button are gone; `.quota-short/.quota-long` tokens live in the light/dark token sets.
- [x] Verify: parity entries `quota-ring-healthy` (0.00%), `quota-ring-error`, `quota-popup-healthy` (1.7%), `quota-popup-error` plus behaviour assertions (opens beside the ring, Escape closes and restores focus, unsupported, error retry) pass in light and dark (98 entries); quota/i18n/theme/layout suites pass.
- [ ] Completed: PR after #433; Windows CI.
### Exact Workspace control boxes — GitHub #435
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Plan: approved mock remains immutable; reproduce whole-box failures before editing app styles.
- [x] Task: Workspace control labels, semantic leading icons, natural padding/line-height boxes, workspace-name-only title button and rail-tab gap match the mock. Test fixture supplies the same variable Workspace name to compare content-dependent widths.
- [x] Verify: 91 entries / zero differences in light and dark locally; ten action-icon/DOM/Node/architecture tests across four Rust suites passed. Approved mock/tolerances unchanged.
- [x] Completed: verified Workspace controls batch committed/pushed to the shared issue-linked branch; Claude retains Room and parity-runner ownership. Workspace card sections continue separately under #427.

### Windows control diagnostics — GitHub #435 / PR #436

- [x] Plan: preserve the approved mock and strict comparison; distinguish locally proven changes from Windows-only failures.
- [x] Task: import labels use the mock's direct flex text structure; failure evidence records root/child boxes, computed styles and actual platform fonts. Diagnostics do not mutate the DOM or change acceptance thresholds.
- [x] Verify: the diagnostics browser self-check covers text/element/comment children, real font evidence, absent elements and unchanged DOM; local import whole-box comparison passes at 1280/840px in both themes. Full 1280px light/dark comparisons each pass 91 entries; seven Rust tests across three suites pass.
- [ ] Verify: Windows import height and avatar crop after the follow-up push; the avatar difference has not reproduced on macOS.
- [ ] Completed: Windows evidence reviewed and PR #436 merged by the coordinator.

Trace: R-210 / UC-202 / QAS-209 / DD-222.

Windows import follow-up (same R-210 / UC-202 / QAS-209 / DD-222 trace):

- [x] Red: the assembled UI with a 15.5px fallback text line still produced a 26px row instead of its natural 27.5px box.
- [x] Task: remove the MCP selector from the old fixed-height rule; its higher specificity defeated the later natural-height rule. The separate optimization control is unchanged.
- [x] Green: actual-browser regression covers both 15.5px and 22px text lines and verifies that every sibling stretches to the row height; parent-box parity remains equal locally. Full light/dark 1280px comparisons each pass 119 entries; 13 Rust tests across three suites pass.
- [ ] Windows: confirm the native fallback font result in CI; no claim of avatar correction accompanies this import fix.

Inline brand follow-up (same R-210 / UC-202 / QAS-209 / DD-222 trace):

- [x] Plan: Windows difference grids locate the remaining avatar differences inside the logo; preserve the approved mock and the existing outer box.
- [x] Task: clone only pinned, embedded Claude Code/Codex SVG templates into the existing avatar boxes in both factories. Configuration/CLI icon URLs are never interpreted as SVG markup. Keep existing image/initial fallbacks.
- [x] Verify: browser regression changes from image-based failure to trusted inline paths with the existing 29/19px agent and 28/20px task boxes; both focused avatar crops match locally. Native Startup/standalone Room documents embed the assets and helper; 23 tests pass across six Rust suites (one existing platform-dependent test ignored).
- [x] Verify: full local 1280px light/dark comparisons each pass 119 entries; focused Clippy passes.
- [ ] Windows: native rerun still required; a local match does not prove Windows acceptance.

### Per-entry parity viewports — GitHub #409 / PR #431
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Plan: port the existing entry viewport contract onto the current isolated-capture runner in a separate issue-linked branch; do not restart #436 CI.
- [x] Red: the real runner rejects an object viewport and ignores entry dimensions while capturing ordinary elements.
- [x] Task: honor array/object dimensions in measurements and assertions, inherit `PARITY_WIDTH` for default entries, and include dimensions in page-state grouping. Keep capture retries, failure evidence and zero pixel/channel tolerance.
- [x] Verify: actual Chrome captures prove object/array/default dimensions, cache separation with identical page scripts, and both assertion forms.
- [x] Verify: full existing 1280px light/dark comparisons each pass 119 entries; Node UI suite and eight architecture/layout tests pass.
- [ ] Completed: commit/push runner unit for PR #431 integration; Windows choice-field crops remain a separate acceptance check.

### Compact agent action icons — GitHub #424
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Plan: preserve action strip behavior and approved height; isolate excess horizontal padding.
- [x] Task: icon-only buttons use zero horizontal padding and a stable non-shrinking 13px SVG; labeled buttons use compact spacing.
- [x] Verify: Red reproduced icon-only text padding; Green: 40 actual button checks in light/dark at 840/1280. The reported 187px strip retains all five actions on one row and every SVG at 13px; verified against the live Claude simulator with temporary CSS injection. Architecture/DOM ID regression also passed (nine Rust tests across three suites).
- [ ] Completed: commit/push and coordinate integration with the pending agent-card PR; release and native Windows verification are outside this unit.

- #424 platform follow-up: Windows reported glyph-width wrapping after the padding fix. Red reproduced locally with 2px letter-spacing; Green uses a bounded five-column strip with ellipsis-capable label spans and 23/22/22px icon-only targets. Ten local tests across four suites pass, including all 40 stressed browser button checks. Windows rerun and #422 updated parity integration remain pending.

### CLI fixture watcher cleanup — PR #431 / GitHub #409
Trace: R-210 / DD-222.

- [x] Plan: inspect actual failing CI; model/reassignment assertions passed, then macOS failed deleting a directory still written by its detached watcher.
- [x] Task: fixture cleanup waits for the owned watcher's terminal record and OS-confirmed process/group absence before deleting; no retry of destructive deletion and no product policy change.
- [x] Verify: 10 local tests across CLI workflow, independent watcher and real role-fallback runtime passed. Windows choice-field parity is a separate failure.
- [ ] Completed: commit/push verified fix on the existing issue-linked branch.

### Integrated anchored choices — GitHub #409 / PR #431
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Plan: integrate the feature with #436 on a separate branch, preserving the approved rail/profile/avatar and capture retry implementation.
- [x] Task: retain role/choice modules, reviewed fallback behavior and watcher cleanup; remove old #425 grid overrides and historical crop allowances. Include every new shared asset in native and simulated documents.
- [x] Verify: 25 tests across seven local suites pass; focused Clippy passes; all ten light-theme choice atoms at 840/1280px compare at zero differing pixels.
- [x] Verify: 40 agent action checks compare exact button boxes to the current approved mock while retaining icon-fit, accessible-name, tooltip, focus and pointer checks. The legacy 187px/2px-letter-spacing grid test is superseded by this approved-layout contract; it is not reported as solved.
- [x] Verify: all 20 choice crops compare at zero pixels. Both 129-entry theme runs passed every item except the old hidden-select selector; the replacement visible-trigger entry then passed in both themes without dropping properties. All Node UI tests pass, plus 33 additional plan/pending/role tests.
- [x] Verify: the 40 current-mock button checks and focused Clippy pass.
- [x] Completed: verified integration checkpoint prepared for #431 coordination; native Windows choice-field crops and main merge acceptance remain open.

Current #424 acceptance remains open: both approved mock and app wrap the natural 167px
strip at 840px. This integration preserves the newer approved natural-width rail; it
does not reinstate the older grid or claim that narrow single-row acceptance is complete.

### Workspace integration preparation — GitHub #427
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Preserve the existing sections/briefing WIP in the named stash until #436 merges.
- [ ] Start the issue-linked implementation branch from updated main after coordinator confirmation.
- [ ] Restore Workspace/Goal sections and shared full briefing without replacing the new rail/profile code.
- [ ] Add a separate attention-marker crop against an approved view where attention is enabled; do not compare the badge-on app to the badge-off view. Keep the existing neutral/waiting avatar entry.
### Bounded browser teardown — GitHub #435
Trace: R-210 / QAS-209 / DD-222.

- [x] Red: the actual CDP driver with an already-exited launcher waits forever for a new exit event; bounded regression reports that missing event.
- [x] Task: skip already-exited launchers, terminate only the owned Windows PID tree, bound both termination command and exit wait, and always remove timer/listener state.
- [x] Verify: actual-driver exited/live cases pass on simulated macOS/Windows; helper tests cover owned tree arguments, missing PID, termination failure and no-exit timeout. Real local brand/import browser checks pass.
- [x] Verify: complete local Node UI suite plus architecture/layout checks pass; native Windows termination remains pending.
- [x] Completed: isolated, locally verified teardown unit ready for coordinator integration; #427 work continues independently.

### Workspace and Goal sections — GitHub #427
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Plan: separate common Workspace fields from Goal-specific objective/actions; reuse the complete Team briefing without opening a run. Contract: docs/design/workspace-structure.md.
- [x] Red: actual UI lacked distinct sections; native Workspace briefing request was absent.
- [x] Task: preserve original IDs/actions and counted Goal list across steps/Room; shared read-only briefing renderer and saved-run boundary, release settings lock before collection.
- [x] Verify: 80 actual section/briefing/title/Room-return checks across light/dark 840/1280; ten native briefing/run-binding tests pass. Full 133-entry light/dark comparisons each show zero differences, including the true attention badge.
- [x] Verify: fixed 36px info row and unchanged tab position are tested; dark attention glyph Red 0.74% -> Green zero pixels.
- [x] Verify: complete Node UI regression, i18n/architecture/layout checks, native document paths and focused Clippy/fmt pass.
- [x] Completed: locally verified sections/briefing/info-row/attention checkpoint ready to publish.
- [x] Task: titlebar order and working global menu implemented with existing commands, correct opener focus and guarded Workspace mutation; conditional update/pre-run inspector behavior retained.
- [x] Verify: 56 real titlebar/menu checks cover light/dark 840/1280, Room preservation and routing.
- [x] Verify: 56 interactive titlebar/menu checks, complete Node UI regression and native/static suites pass; added version/divider/menu comparisons catch muted-color differences.
- [x] Final integration: only #427 feature commits replayed on main; full local light/dark matrix each passes 136 entries. Windows verification proceeds separately.

#427 local checkpoint before #436 Windows follow-up: native Workspace briefing/Room routing, existing briefing/run bindings pass10tests3suites; UI section/Room-return/complete briefing64checks pass; Clippy passes. First100-entry840 light/dark comparison passes (13 authored1280-only asserts skipped). Expanded104-entry1280 comparison leaves the heading-to-tabs rhythm assertion; implement the mock's actual fixed info row instead of preserving the earlier margin approximation. This uncommitted unit is stashed while the prerequisite Windows #435 failures are corrected.

Current execution queue (Codex, project AgentConductor): #427 implementation is running;
#436 is an integration dependency only. Next unblocked units are #429, #430 and #420;
#420 coverage inventory is preserved for its separate unit and #424 has a measured proposal.
Each unit records verification, commit and next action in AgentMemory and its issue;
CI waiting must not stop independent implementation. The earlier stash checkpoint above
is historical: work resumed from #435 head and will rebase onto main after #436 merges.

### Attention glyph theme-contract correction — GitHub #427
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Red: latest-main `interface_theme` rejects the hard-coded attention glyph colour.
- [x] Task: use a semantic `--attention-ink` token in both themes, preserving the approved white glyph exactly.
- [x] Verify: all six theme-contract tests and existing trusted-brand browser regression pass; colour bytes and geometry are unchanged.
### Embedded OpenCode mark — GitHub #439
Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / QAS-209 / DD-222.

- [x] Plan: amend the existing architecture trace before implementation; use the same pinned upstream revision and verify its license.
- [x] License: upstream SVG revision ea434b96e75813517b377825e01c0df61dee8836; MIT license bytes match the vendored notice; SHA-256 recorded during task.
- [x] Red: native OpenCode brand contract fails without the new embedded mark.
- [x] Task: extend existing assets/map/templates/renderer/simulator; retain custom fallback and no-runtime-discovery behavior.
- [x] Verify: native and real browser light/dark 840/1280 checks; source/license/layout regressions.
- [x] Completed: isolated commit and PR prepared; AgentMemory/wiki checkpoint recorded. Local Node UI suite, warning-denied Clippy, native icon and browser checks pass. Latest-main integration exposed a separate #427 hard-coded attention colour; PR #443 corrected it and all six theme-contract tests pass. Windows rendering remains separate.

### Token usage accounting — GitHub #441

- [x] Plan: record the requirement R-214 through the whole chain (BG-169, SF-202, UC-206, FR-208 / NFR-95, QAS-213, DDR-61, DD-226) before any code; the user asked for input/output tokens per task, rolled up per Goal and per Workspace.
- [ ] Task: specify the data model in the issue: append-only per-attempt `usage` records, unreported versus zero, idempotent replay keyed by task and attempt, derived Goal and Workspace totals, the rule for deleted Goals.
- [ ] Task: parser fixtures per CLI (claude, codex, opencode, custom) for reported, partial and absent usage; tests first.
- [ ] Task: ledger persistence in the task record with restart replay and concurrent-writer tests.
- [ ] Task: surfaces — task inspector Session metrics, Goal row and result popup totals, Workspace total; localized; parity entries.
- [ ] Verify: unit and integration tests (task → Goal → Workspace), adversarial retry/resume/restart cases, full suite on macOS and Windows.
- [ ] Completed: implemented, verified and merged; GitHub #441 closed.

Trace: R-214 / UC-206 / QAS-213 / DD-226.

### Goal-specific planning confirmation — GitHub #429
Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / NFR-09 / QAS-209 / DD-222.

- [x] Plan: audit inherited coordinator/model/roles, preserved historical proposal boundaries and existing native model/revision validation; amend the complete architecture chain.
- [x] Red: tests require explicit Goal/planner evidence, cancellation and changed-context rejection.
- [x] Task: reuse modal and existing planning requests, retain the informational planning row and five worker roles.
- [x] Verify: real planner argv/local-v1→local-v2, inherited defaults and unchanged prior Goal plan; browser light/dark 840/1280 covers generation/import, cancel, changed Goal and post-baseline changes. All 42 tests across 12 local suites pass, including complete Node UI regression; warning-denied Clippy and fmt pass on main with #431.
- [x] Completed: isolated issue-linked implementation and PR prepared; AgentMemory/wiki checkpoint recorded. Source/test files remain below 300 lines; Windows native UI acceptance remains separate.

### Manual model choice on remaining surfaces — GitHub #430, profile fallback unit

- [x] Inventory: coordinator and worker-role models already accept a hand-entered id; the profile editor's fallback model and the running-task inspector model did not.
- [x] Red: `choice_controls/profile_fallback.cjs` fails because a catalog-less fallback agent offers no manual entry.
- [x] Task: the profile editor's fallback model is an anchored choice with manual entry, registered through the same native `catalog` request; a changed fallback agent never keeps the entered model.
- [x] Verify: four theme/width runs pass; `choice_controls`, `node_runtime`, `architecture_trace`, `fallback_models`, `model_catalogs` suites pass; no new polling, API key or discovery command.
- [x] Follow-up: the running-task inspector model is the next unit (below); backend `validate_model` only accepts the plan agent's observed catalog.

Trace: R-210 / UC-202 / DD-222.

### Messenger identity-safe workspace import — GitHub #523

- [x] Plan: amend DD-59 so shared settings do not transfer messenger identity or decision authority; export and import both clear activation, approvers and reply routing. The fix is independent of the #520 channel abstraction for backporting.
- [x] Task / Red: `tests/messenger_import_security.rs` verifies export and import with hostile identity values on Unix and Windows; `tests/workspace_share.rs` checks persisted settings and local configuration preservation.
- [x] Task / Green: one `Settings` helper clears delivery/decision activation, approvers and Slack routing on both export and import.
- [x] Verify / focused: hostile export/import and workspace-share integration tests, architecture trace, formatting and whitespace checks pass; changed Rust files stay within 300 lines.
- [x] Verify / full suite: `cargo test --all-targets --locked --no-fail-fast` completed on the pre-rebase head; every target passed except `design_parity`, which reports two dark-theme `hover-agent-remove` color mismatches in unchanged `src/ui/startup.css` (tracked by the open #420 parity matrix).
- [x] Verify / rebased head: focused security/share suites (4 tests), architecture trace, `cargo fmt --check`, `git diff --check`, and warning-denied all-target Clippy pass on `65c26d91`.
- [ ] Complete: await macOS/Windows checks, human review and merge of issue-linked PR #526; keep the unrelated parity defect tracked under #420.

Trace: R-52 / BG-20 / SF-43 / UC-42 / FR-37 / NFR-18 / QAS-44 / DDR-15 / DD-59.

### Source bound: native guard session identifiers — GitHub #472

- [x] Plan: separate OS-backed session identifier generation from the native guard while preserving its public API and entropy source.
- [x] Red: the focused layout test reports 313 lines in `src/native_guard.rs` against the 300-line area limit.
- [x] Task: move UUID generation and its existing OS random implementation into a private session module; retain the original public path.
- [x] Verify: session ID shape and uniqueness, guard decisions, session leases, architecture trace and source layout pass locally; all-target Clippy passes.
- [ ] Completed: full regression and platform verification, merge the issue-linked PR; the wider #472 limit remains open.

Trace: R-35 / DD-37 / DD-41.

### Manual model choice in the task inspector — GitHub #430, inspector unit

- [x] Red: `register_model` is missing (`recovery.rs`) and the inspector model offers no manual entry (`choice_controls/inspector_model.cjs`).
- [x] Task: `session-model --register` adds a model id the CLI did not report to the task agent's catalog as a manual entry, validates it like any model (leading dash, whitespace, `{model}` binding) and applies it; a rejected id changes nothing; only a stopped run (the running-run queue is unchanged).
- [x] Task: the inspector model is an anchored choice with manual entry when the agent has no catalog or a manual one and the task is editable; submitting sends one register-and-apply `model` action.
- [x] Verify: workflow, CLI and browser tests (light/dark × 840/1280); no new polling, API key or discovery command.
- [ ] Completed: PR merged; GitHub #430 closed together with the profile fallback unit (#448).

Trace: R-210 / UC-202 / DD-222.

### Planning browser action settlement — GitHub #466
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Plan: reproduce the #429 acceptance failure without changing production guards; post-prepare snapshot latency keeps Import Plan disabled beyond the test’s 500ms delay. A 5200ms idle-only poll experiment passes.
- [x] Red: delayed post-prepare snapshot reproduces missing pick_file / unopened first modal with #464 diagnostics.
- [x] Task: wait for actual action settlement before the next interaction; retain the deterministic delay and all confirmation assertions.
- [x] Verify: delayed actual assembled-browser flow passes at 840/1280 in both themes; Clippy/fmt pass. Negative baseline test requires actual rejection and action settlement.
- [x] Verify: complete local `cargo test --all-targets --locked --no-fail-fast` exits zero: 842 passed, zero failed, 15 ignored across 270 suites. Windows native behavior remains a separate check.
- [x] Completed: isolated issue-linked PR #467, AgentMemory/wiki checkpoint recorded; own scratch reproductions can be removed after integration.

### Whole-milestone acceptance — GitHub #420
Trace: R-210 / R-211 / R-212 / R-213 / BG-165 / SF-198 / UC-202 / UC-203 / UC-204 / UC-205 / QAS-209 / QAS-210 / QAS-211 / QAS-212 / DDR-58 / DDR-59 / DDR-60 / DD-222 / DD-223 / DD-224 / DD-225.

- [x] Plan: inspect current test bodies, preserved coverage-map draft and native/UI boundaries; baseline main be76d974 passes 842 tests with 15 ignored. Record the independent 300-line compliance bug #472 instead of accepting the stale 500-line gate.
- [x] Task: adopt a truthful requirement-to-unit/integration map; nested evidence gate fails on nonexistent/traversing references and passes actual documents.
- [x] Task: actual Rust driver runs light/dark × 840/1280, separate capture directories, all 146 entries per cell permitted; full four-cell local pixel run passes. Dedicated viewport regressions remain explicit and failure artifacts are retained.
- [x] Task: joined lifecycle (15 assertions/cell), quota/surface flow (18 assertions/cell), phase continuation and adversarial mutation/alias tests added; four browser cells pass. Production Goal race #475 fixed separately and integrated. Native and simulated boundaries remain explicit.
- [x] Task: non-publishing release gate implemented and v0.2.0 publication wired through it. Offline fixtures pass; live candidate check correctly reports unresolved blockers.
- [x] Verify locally: 852 Rust/Node cases pass, zero fail, 16 explicit ignores across 275 suites; four strict pixel cells pass in 544.65 seconds, Clippy/fmt pass. PR #478 fixes the separate Python fixture; all 45 cases pass after main integration.
- [ ] Verify platform: record macOS/Windows CI and real Windows Explorer/junction execution evidence.
- [ ] Completed: every issue acceptance item proven, PR/evidence/wiki/AgentMemory updated and own temporary artifacts cleaned. Until then #420 remains open.

### New Goal context transition preserves edits — GitHub #475
Trace: R-210 / R-213 / UC-202 / UC-205 / QAS-209 / QAS-212 / DD-222 / DD-225.

- [x] Plan: joined #420 flow reproduces empty second Goal and no save request; action’s first poll paints empty fields before change_goal clears draft and starts its second poll.
- [x] Red: hold the second snapshot and require edit/save controls to remain unavailable until the target Goal is ready.
- [x] Task: guard the entire asynchronous transition, keep a valid draft and restore controls on success/refusal without adding a timer or request.
- [x] Verify: both themes at 840/1280, refused transition and existing Goal controls; full Node behavior suite passes, plus Clippy/fmt. Native Goal persistence and source/architecture checks run in the same affected suite.
- [x] Completed: PR #476 merged at 9af04ea9 and replayed into #420; verification logs retained locally and own scratch files cleaned.

### Goal transition quota fixture — GitHub #475 follow-up
Trace: R-210 / UC-202 / QAS-209 / DD-222.

- [x] Red: the separate local Python CI suite fails 1/45 because its extracted busy() test does not define goalChanging after PR #476.
- [x] Task: initialize the test state and assert Goal transitions suppress auto-discovery without advancing another agent's quota cooldown. Production code is unchanged.
- [x] Verify: full local Python discovery on this linked main-based branch passes all 45 tests; the two scheduler cases retain actual extracted production functions.
- [x] Completed: PR #478 merged at 86d7c044, applied to #420; own branch/checkpoint cleanup follows the merge.

#420 coverage correction: the reported element count included 14 behavior
assertions skipped at 840 by an inherited guard. The 852-pass checkpoint is
valid for what ran, but cannot establish every-entry four-cell coverage. Add a
forced-failing assertion subprocess test first, remove the implicit width skip,
then verify actual narrow behavior and all four strict cells again.


### Step tabs follow their captions and the approved mock — GitHub #473

- [x] Report: nearly equal captions had very different tab widths (app 147 vs 193 px, mock 117 vs 158 px at 1280) because groups split the row 3:2:1.2 and tabs shared the leftover; the strict parity set did not compare tab widths, so it passed.
- [x] Red: `step_tab_widths_runtime.cjs` fails with 31–94 px of free space per tab; parity entries for every tab box, position and number box (width/height/dl/dt, pixel diff) added.
- [x] Task: tabs and groups take their natural width and shrink only when the row is full; tab, number, group and selected-tab boxes follow the mock (16 px number, 3 px padding, 7 px gap, 2 px selected top border, surface fill). The approved mock's groups and tabs changed the same way, by the user's word 'app or mock'.
- [x] Verify: light/dark × 1280/840 parity 0 (159/156 entries), including pixel crops of every tab and group; the dimmed disabled step is an app-only state the mock does not show, compared with steps enabled.
- [x] Follow-up red: at narrow widths the mock did not shrink and individual app tabs had no full-caption hover title; `step_tabs_geometry.cjs` reproduces both.
- [x] Task: shrink the mock like the app, add localized per-tab titles and compare equal inner window widths without changing pixel tolerances.
- [ ] Verify and complete: full local parity, Windows font rendering, merge the issue-linked PR and close #473.

Trace: R-210 / UC-202 / DD-222.

### About screen — GitHub #468

- [x] Plan: record the requirement R-215 through the whole chain (BG-170, SF-203, UC-207, FR-209 / NFR-96, QAS-214, DDR-62, DD-227); the user asked for a centered first-start/after-update dialog, reachable from the menu, with description, credits and CLI install guidance.
- [x] Task: mock added to the approved goal-screen mock (light/dark), `about-dialog` strict parity entry.
- [x] Task: backend `about_status` / `about_seen` over the preferences file; UI fragment, menu item, i18n (en/ko), first-start check.
- [x] Verify: Rust preference test, `tests/about_runtime.cjs` in four theme/width cells, parity 0 differences, i18n/theme contracts.
- [ ] Completed: full local suite, merged; GitHub #468 closed.

Trace: R-215 / UC-207 / QAS-214 / DD-227.

### Browser test navigation race — GitHub #479

- [x] Red: `tests/cdp_goto_runtime.cjs` holds a response body for 11 s; the old `goto()` gave up waiting for the load event after 10 s and the next `eval` read a document without `documentElement` (the macOS `roles.cjs` failure on #469).
- [x] Task: `goto()` waits for the lifecycle `load` event of its own navigation (`loaderId`), fails after 60 s with the URL instead of continuing silently; hash-only navigations keep the short settle wait.
- [ ] Verify: Node UI suite and strict design parity on macOS; Windows through CI.

Trace: R-210 / UC-202 / DD-222.

### Parity evidence stability — GitHub #420
Trace: R-210 / R-211 / UC-202 / UC-203 / QAS-209 / QAS-210 / DD-222 / DD-223.

Evidence stability correction: a controlled fake browser returns no
retained target on all five capture attempts, yet the previous runner compares
identical white images and exits zero. Add a deterministic negative regression,
fail closed at the existing retry budget, retain success on the fifth attempt,
and route preset reload through the existing awaited navigation helper instead
of evaluating reload and sleeping 1200ms. No comparison tolerance changes.

- [x] Red: all five unstable captures compare equal and falsely exit zero; after the retry guard, the separate unsettled-reload fixture still fails.
- [x] Task: reject exhausted captures, retain fifth-attempt success and await the existing navigation helper for preset reload. Deterministic negative/positive cases pass.
- [x] Task: Windows-only junction fixture uses a static raw cmd command, quoted environment variables and disabled delayed expansion; product code unchanged.
- [ ] Verify: fresh strict matrix and complete Node harness; native Windows junction/Explorer execution must be established by the runner.
- [ ] Completed: #420 stays open until full evidence, platform receipts and cleanup are complete.

### Windows parity fixture consistency — GitHub #420
Trace: R-210 / R-211 / UC-202 / UC-203 / QAS-209 / QAS-210 / DD-222 / DD-223.

- [x] Red: Windows job126912839758 proves the junction command syntax error, mixed path separators and 23 narrow tab differences; root reference client width is 806 versus app840. The direct client-width regression reproduces 806/840 on macOS too.
- [x] Task: use a static raw cmd command for the junction and native Path::join for per-cell output.
- [x] Task: align only the reference frame client width, preserving approved interior CSS, frame height and pixel tolerances; direct actual app/mock probes pass at both widths/themes.
- [ ] Verify: fresh strict matrix and Node harness after alignment; Windows must prove the corrected junction and viewport on its runner.
- [ ] Completed: do not close #420 until these platform failures are resolved.

#420 matrix diagnostics: the old driver panicked at the first failed cell and
hid the other three. The subprocess regression now forces CI failure and
requires all four distinct calls before the final failure. Aggregate failures
only after completing the matrix; do not retry or discard any failed cell.

## #472 process ownership and supervision increment

Trace: R-35 → BG-05 → SF-12 → C-04/NFR-07 → QAS-12 → DDR-04/DDR-06 → DD-41.

- [x] Plan: inspect public callers, persistent owner records, control cancellation and platform boundaries; preserve existing public paths and trust/approval behavior.
- [x] Task / Red: `tests/process_layout.rs` rejects the original 467-line facade.
- [x] Task / Green: separate the facade (119 lines), ownership (82) and supervision (276), with no new runtime dependency. Moved bodies match the original except imports/visibility.
- [x] Verify: 27 focused local tests pass; one authenticated Claude metadata test remains explicitly ignored.
- [x] Verify: full local `cargo test --all-targets --locked --no-fail-fast` on source `0412e485` exits 0: 844 passed, 0 failed, 15 explicitly ignored across 272 suites. Main-baseline light/dark parity (319.40s), Node harness, Clippy warnings-denied, formatting and whitespace checks pass. This is not a four-cell #420 or live-provider claim.
- [ ] Complete: publish the separate main-based area PR and verify its platform checks before integration. Global 300-line policy rollout remains deferred until every area complies.

### About dialog integer geometry — GitHub #482

- [x] Plan: macOS CI showed ±1–2 level differences in a few hundred `about-dialog` pixels on some runs only; remove the fractional layout that makes the raster phase of rounded boxes unstable instead of adding any tolerance.
- [x] Task: integer line-heights in the mock and the app (13px/22px text, 18px/22px title, 12px/17px code, 12px/19px credit) and a 64px minimum Copy button width; `verification.json` source hash refreshed.
- [x] Verify: strict parity 0 differences in light/dark × 1280/840, About browser test, i18n/theme/layout contracts.
- [ ] Completed: three consecutive macOS CI runs without an `about-dialog` difference; GitHub #482 closed.

Trace: R-215 / UC-207 / QAS-214 / DD-227.

#420 local About integration receipt: on source `6a2d9f73` (including #483), the strict driver completed light/dark × 840/1280 with 160 relevant entries per cell and no differences; `cargo test --locked --test design_parity -- --nocapture` exited 0 in 527.58 seconds. Four isolated capture directories each contain 278 PNGs. This is a macOS receipt; Windows and the final integrated source remain unverified. Local evidence: `.agentconductor/verification/issue-420/about-integrated/`.

## #472 Cocoa callback module increment

Trace: R-35 → BG-05 → SF-12 → C-04/NFR-07 → QAS-12 → DDR-04/DDR-06 → DD-41.

- [x] Plan: preserve the Cocoa facade, callback ABIs, trust checks, request limit, reply block lifetime, main-thread delivery and existing native close/menu behavior.
- [x] Red: `tests/cocoa_layout.rs` rejects the original 494-line Cocoa facade.
- [x] Task: move WebKit callback responsibilities into a private child module; facade 292 lines, callbacks 206 lines. The moved callback bodies and ABI declarations match the original byte-for-byte except the required module visibility and import.
- [x] Verify: Cocoa layout, architecture and close-window tests pass locally (9 tests); the live Claude metadata test remains explicitly ignored. Default macOS all-target Clippy with warnings denied passes.
- [x] Verify: full local all-target regression on source `3df36abb` exits 0: 844 passed, 0 failed, 15 explicitly ignored across 272 suites.
- [ ] Verify: Windows platform checks; no native window or live-provider claim.
- [ ] Complete: separate issue-linked PR and recorded cross-platform evidence. Global 300-line enforcement follows completion of all areas.

### Source bound: quota terminal — GitHub #472

- [x] Plan: split `src/quota/terminal.rs` (493 lines) toward the 300-line bound with no behaviour change: screen recognition (`terminal/screens.rs`), `/usage` parsing (`terminal/parse.rs`) and the session driver (`terminal.rs`); public paths are re-exported unchanged.
- [x] Verify: full local `cargo test --all-targets --locked` 843 passed, 0 failed; warning-denied Clippy; Windows module (`terminal/windows.rs`) unchanged and reaches the moved items through the same `super::` names (Windows through CI).
- [ ] Completed: the remaining files over 300 lines (tracked on #472) and the 300-line gate in `tests/source_layout.rs`.

Trace: R-210 / UC-202 / DD-222.

### Windows fallback test contention — GitHub #480

- [x] Plan: the Windows job log of #469 showed nine parallel workflow tests starving each other on a 2-vCPU runner (one finished in 5 s, others ran longer than 60 s and hit their bounded waits; all passed on re-run); the waits measured the runner, not the product.
- [x] Task: `tests/fallback.rs` runs at most two workflow tests at a time through one shared semaphore; no assertion or budget changed.
- [ ] Verify: three consecutive Windows CI runs without `worker did not start` or the 60 s fallback-chain timeout; GitHub #480 closed after that.

Trace: R-210 / UC-202 / DD-222.

### Queued planning-dialog close event — GitHub #484
Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / NFR-09 / QAS-209 / DD-222.

- [x] Plan: inspect both generation/import callers and shared confirmation; preserve selection evidence, revision/context guards and native form behavior. Reopen #484 because #485 added diagnostics only.
- [x] Red: the VM regression delivers the previous close event while the next dialog is open; the actual assembled Chrome flow reproduces the CI state (confirm return value, enabled controls, no save/baseline/read_plan request).
- [x] Task: settle each submitted or cancelled decision in its own invocation; ignore stale close events while reopened. VM order regression and existing confirmation guards pass; real Chrome light/dark × 840/1280 all pass with the forced late event.
- [x] Verify: deterministic VM regression and existing confirmation guards pass; actual browser light/dark × 840/1280 passes in ten consecutive local runs with two owned CPU-load workers (40 cases), both workers terminated afterward.
- [x] Verify: full local `cargo test --all-targets --locked --no-fail-fast` on source `74c3036b` exits 0: 843 passed, 0 failed, 15 ignored across 271 suites, including the main-baseline light/dark parity and complete Node UI harness. Clippy warnings-denied and formatting pass. Windows platform acceptance remains separate.
- [ ] Completed: isolated linked main-based PR, AgentMemory/wiki receipts, integration and actual platform acceptance.

### First-workspace dialog can be cancelled — GitHub #490

- [x] Plan: user report 2026-11-05: the "Name the new workspace" dialog has no Cancel on the first start (hidden and Escape blocked by #226); R-185 amended instead of leaving a contradiction.
- [x] Task: the dialog keeps its Cancel button and Escape in every case; nothing is created, the placeholder stays hidden, the question returns on the next page load.
- [x] Verify: `tests/first_workspace_runtime.cjs` (Red: old assertions fail, now cancel visible and Escape allowed), `launch_workspace` Rust wrapper.
- [ ] Completed: merged; GitHub #490 closed.

Trace: R-185 / UC-202 / DD-222.

### Step tab horizontal padding — GitHub #493

- [x] Plan: user report 2026-11-05: the stepper tabs have almost no space left and right of the caption (3px after #473); the approved mock changes together with the app.
- [x] Task: 7px each side in the app and in the mock (the largest value at which the 840px mock frame, 32px narrower than the window, still fits the strip); mock step groups and tabs no longer shrink, so no caption is cut with an ellipsis.
- [x] Verify: strict parity 0 differences in light/dark × 1280/840 (160/157 entries), `tests/step_tab_widths_runtime.cjs`.
- [ ] Completed: merged; GitHub #493 closed.

Trace: R-210 / UC-202 / DD-222.

### Rail tab caption "Phase·Task" — GitHub #496

- [x] Plan: user request 2026-11-05: the left panel's second tab shows an ellipsis in English ("Phases & tasks"); its English caption becomes "Phase·Task" (middle dot). The Korean caption "단계·작업" and the approved mock stay unchanged (user: keep the Korean as is).
- [x] Verify: `tests/rail_tabs_runtime.cjs`, no truncation (scrollWidth = clientWidth) at 840 and 1280, strict parity 0 differences in light/dark × 1280/840, i18n/theme contracts.
- [ ] Completed: merged; GitHub #496 closed.

Trace: R-210 / UC-202 / DD-222.

#420 latest main integration receipt: source `df29a39a` passed the strict macOS four-cell matrix in 527.15 seconds. Main `60f1ba99` then changed only one English rail label and appended its plan record; after integration, architecture/evidence/i18n/matrix tests (15) and the 1280px tab-width browser test passed. The matrix simulator defaults to Korean; its prior receipt is not presented as a fresh four-cell run on the later source. Windows About remains unverified after the latest integration.

#420 exact-head receipt: merge commit `4c2aaabe` (main `552f0797`) passed
`cargo test --locked --test design_parity -- --nocapture` locally: 1 test,
534.38 seconds. This reruns the strict light/dark × 840/1280 pixel matrix after
integrating #504's step-tab correction. `cargo fmt --all -- --check` and
`git diff --check` also pass. The complete Node harness and native Windows
acceptance remain pending; no platform-wide completion is claimed.

#420 latest-main receipt: current main `29959385` is integrated at `eea275ad`.
It adds the #472 MCP-import module split and plan record, with no UI changes.
Focused `architecture_trace`, `source_layout`, and `mcp_imports` suites pass
(10 tests); formatting and whitespace checks pass. The strict visual matrix
receipt remains the earlier post-#504 run at `4c2aaabe`; it was not rerun for
this unrelated extraction. Windows acceptance remains pending.

### Narrow agent action strip — GitHub #424
Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / NFR-09 / QAS-209 / DD-222.

- [x] Plan: inspect latest app and approved reference; preserve all actions and the original icon and focus behavior.
- [x] Red: actual assembled Chrome at 840px renders the tools row at 48px rather than 22px.
- [x] Task: align narrow-width gaps and non-delete horizontal padding in both the app and approved reference; preserve reorder click widths.
- [x] Verify: actual Chrome app/reference light/dark × 840/1280 in Korean, English 840px without clipped labels, and existing icon/focus/name/cursor checks; 14 focused Rust tests pass.
- [ ] Verify: full local regression and Windows platform evidence; screenshot recapture remains deferred.
- [ ] Complete: issue-linked main PR and platform evidence.

### Startup screen accessibility — GitHub #1148 (0.2.27)

Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / QAS-209 / DD-222.

- [x] Plan: use the startup review to scope the six layout, accessibility and CSS findings.
- [x] Task: fix the six findings and align the approved mock with the new geometry and light token.
- [x] Verify: reproduce the 2.34px save-note failure and check the corrected layout, targets, contrast and reduced motion in the 640px startup simulator.
- [ ] Complete: include the change in the grouped release validation and refresh the distribution screenshots.

### Source bound: quota display — GitHub #472

- [x] Plan: split `src/quota/display.rs` (409 lines) with no behaviour change: local time helpers (`display/clock.rs`) and window labels (`display/labels.rs`); `display.rs` keeps the badge and row builders (295 lines) and the public paths are unchanged.
- [x] Verify: full local `cargo test --all-targets --locked`, warning-denied Clippy.
- [ ] Completed: the remaining files over 300 lines (tracked on #472).

Trace: R-210 / UC-202 / DD-222.

### Source bound: state memory access — GitHub #472

- [x] Plan: separate memory outbox delivery and search access from state record transactions without changing the public Store API or database schema.
- [x] Red: the focused layout test rejects the original 318-line state records module.
- [x] Task: move the three memory access methods into `state/memory.rs`; audit, outbox insertion and receipt writes remain in their original atomic transactions.
- [x] Verify: memory delivery, recall, state, activity, architecture and layout tests pass locally; all-target Clippy passes.
- [ ] Complete: full local regression and platform verification, then merge this issue-linked unit; #472 remains open for other files and the global gate.

Trace: R-35 / DD-41.

### Source bound: messenger secrets — GitHub #472

- [x] Plan: split `src/messenger.rs` (389 lines) with no behaviour change: the per-workspace webhook URL and named secrets move to `messenger/secrets.rs` (107 lines), `messenger.rs` keeps settings, payloads and delivery (288 lines); the public paths are re-exported unchanged.
- [x] Verify: full local `cargo test --all-targets --locked`, warning-denied Clippy.
- [ ] Completed: the remaining files over 300 lines (tracked on #472).

Trace: R-210 / UC-202 / DD-222.

### Source bound: self-update — GitHub #472

- [x] Plan: split `src/update.rs` (458 lines) with no behaviour change: download, checksum and unpack move to `update/install.rs` (81 lines); swapping the running executable and cleaning up after the restart move to `update/replace.rs` (129 lines); `update.rs` keeps release lookup, status and restart (263 lines). The public paths (`verify`, `replace`, `leftover`, `after_restart`) are re-exported unchanged.
- [x] Verify: `tests/update.rs`, `tests/update_downloads.rs`, `tests/update_blockers.rs`, library unit tests, architecture trace, warning-denied Clippy; the full suite runs in CI.
- [ ] Completed: the remaining files over 300 lines (tracked on #472).

Trace: R-210 / UC-202 / DD-222.

### Source bound: tool-call guard — GitHub #472

- [x] Plan: split `src/guard.rs` (458 lines) with no behaviour change: file identity and alias checks (including the Windows handle identity) move to `guard/identity.rs` (94 lines), path spellings and input-shape helpers to `guard/spelling.rs` (60 lines), and the Grep/Glob decision to `guard/search.rs` (84 lines); `guard.rs` keeps the policy type, workspace checks and `classify` (241 lines). `crate::guard::windows_identity` stays available on Windows.
- [x] Verify: guard policy, command-form, guarded-control, native-guard coordinator and env-guard tests on macOS, warning-denied Clippy; the Windows build and tests run in CI (not compiled locally).
- [ ] Completed: the remaining files over 300 lines (tracked on #472).

Trace: R-210 / UC-202 / DD-222.

### Source bound: git repository — GitHub #472

- [x] Plan: split `src/git.rs` (436 lines) with no behaviour change: workspace snapshots, changed-path scope checks and candidate merges move to `git/snapshot.rs` (157 lines, with `Snapshot`); linked worktree creation and removal move to `git/worktrees.rs` (58 lines); `git.rs` keeps opening, command invocation, export and `git_path` (236 lines). `Repository` and `Snapshot` keep their public paths.
- [x] Verify: git, git-head, scope-recovery, snapshot, worktree-cleanup and checkpoint tests, warning-denied Clippy; the full suite runs in CI.
- [ ] Completed: the remaining files over 300 lines (tracked on #472).

Trace: R-210 / UC-202 / DD-222.

### Source bound: review round — GitHub #472

- [x] Plan: split `src/workflow/review.rs` (442 lines) with no behaviour change: applying a coordinator review moves to `workflow/review/apply.rs` (125 lines) and the review request/response round to `workflow/review/request.rs` (236 lines); `review.rs` keeps the evidence helpers (91 lines). The public paths (`review`, `apply_review`) and the workflow-internal helpers are re-exported unchanged.
- [x] Verify: review, workflow, prompt-form and read-only-load tests, warning-denied Clippy; the full suite runs in CI.
- [ ] Completed: the remaining files over 300 lines (tracked on #472).

Trace: R-210 / UC-202 / DD-222.

### Source bound: MCP imports — GitHub #472

- [x] Plan: split `src/mcp/imports.rs` (445 lines) with no behaviour change: issue-reference parsing moves to `mcp/imports/references.rs` (51 lines) and applying/storing/loading imports to `mcp/imports/store.rs` (145 lines); `imports.rs` keeps the preview and discovery (260 lines). The public paths (`Reference`, `references`, `apply`, `context`, `store`, `load`) are re-exported unchanged.
- [x] Verify: the ten MCP integration tests (sources, config, header references, imports, large sources, planner, remote, bindings, suggestions, workspace), warning-denied Clippy; the full suite runs in CI.
- [ ] Completed: the remaining files over 300 lines (tracked on #472).

Trace: R-210 / UC-202 / DD-222.

### New workspace dialog: Create is not tied to unrelated work — GitHub #511

- [x] Plan: `renderButtons()` disabled **Create** with the shared `mutating` flag, so a quota refresh, model discovery or any other `action()` blocked it with no reason, and `action()` re-rendered only after the follow-up `poll()`. **Create** now follows only its own `creating` flag; when other work is running it shows `startup.create_waits_for_running_work`, waits (at most 90 s) and then creates the workspace; `action()` re-renders the buttons before `poll()`. Released as hotfix 0.1.59 from v0.1.58 (`release/0.1.x`, PR #512); this unit ports the same change to `main` for 0.2.0.
- [x] Verify: `tests/create_workspace_runtime.cjs` (red on the unfixed code, green now, 40 consecutive runs), `tests/approval_feedback_runtime.cjs`, `tests/launch_workspace.rs`, all Node runtime tests, i18n and startup contract tests.
- [ ] Completed: merged to main; GitHub #511 closes with the 0.1.59 release.

Trace: R-185 / UC-202 / DD-222.

### Messenger channel interface, phase 1 — GitHub #515, #517

- [x] Plan: introduce `messenger::Channel` (id, `Capabilities`, `uses_template`, `notice_body`, `fetch_replies`) and one registry; `Kind` becomes the registered id with the same stored text; Slack (`messenger/slack.rs`) and the company webhook with its relay mode (`messenger/webhook.rs`) move behind it with unchanged behavior; `inbound.rs` asks the channel for replies and keeps authorization, request-code binding and audit in the core (it also drops from 383 to 269 lines). DD-228.
- [x] Verify: the existing messenger tests pass unmodified (`messenger`, `messenger_inbound`, `messenger_renotify`, `messenger_settings`, `messenger_decision_parse`); new `tests/messenger_channels.rs` (registry, capabilities, stored `kind`, unknown ids refused, settings compatibility); architecture trace; warning-denied Clippy.
- [ ] Completed: phases 2 and 3 (#518, #519); release in 0.1.60 only on request.

Trace: R-43 / UC-34 / QAS-35 / DD-228.

### Messenger notices, settings and conversation: design — GitHub #515, #518, #519

- [x] Plan: DD-229 (event catalogue, actionable codes, detail, throttle, restart state, channel-owned settings, import/export identity rule) and DD-230 (conversation capability, assumptions, authorization, allowed and forbidden actions, routing, limits, prompt handling, audit, required tests) written; implementation of #518 and #519 is assigned to Codex, review and release mechanics to Claude.
- [ ] Verify: each Codex PR cites the DD-229/DD-230 rows it implements and the tests listed there.
- [ ] Completed: release 0.1.60 only on request.

Trace: R-43 / UC-34 / QAS-35 / DD-229.

### Coordinator chat: live progress in the working bubble (main port) — GitHub #514

- [x] Plan: port of the 0.1.59 change to `main` (tracked in #524): the chat job snapshot carries `output` (bytes, last write) and `progress` (at most eight `{kind, text}` items, each at most 120 characters, from the last 64 KiB of the CLI's `stdout.jsonl`; Claude `tool_use`/`text` and Codex `command_execution`/`mcp_tool_call`/`agent_message` events); the page renders them inside the one working bubble, updates only the status label every second, keeps a scrolled-up reader in place and replaces the bubble with the answer in the same redraw.
- [x] Verify: `src/ui/setup/chat_progress.rs` unit tests, `tests/chat_progress_runtime.cjs`, `tests/chat_runtime.cjs`, i18n/startup contract tests, Python and Node suites.
- [ ] Completed: merged to main; GitHub #514 closes with the 0.1.59 release.

Trace: R-185 / UC-202 / DD-222.

### Messenger design review fixes — GitHub #515, #519

- [x] Plan: Codex's review of DD-229/DD-230 (seven findings) is applied: an explicit event catalogue schema and rows; actionable notices exempt from the throttle; run-bound collision-safe codes; `identity` flag on channel fields and one sanitizer covering `talkers`; the `Incoming` message contract for phase 3; a durable inbox so no message is lost while a chat is in flight; own-message recognition by authenticated identity.
- [x] Verify: `architecture_trace`; Codex re-reviews before #518 and #519 implementation treats the design as approved.
- [ ] Completed: implementation in #518, #519.

Trace: R-43 / UC-34 / QAS-35 / DD-229 / DD-230.

### Messenger event catalogue (DD-229) — GitHub #518

- [x] Plan: `messenger/events.rs` holds the catalogue (id, message id, source, actionable, throttle key, detail) as the single source of the event ids; `EVENTS` is derived from it; the Korean and English texts move from the literal `label()` into `messenger.event.<id>` in the message catalogs with identical wording. No behavior change.
- [x] Verify: `tests/messenger_events.rs` (all nine texts in both languages equal the previous literals; the dialog list equals the catalogue; only tool requests are actionable); the existing messenger tests pass unmodified; i18n and message contracts; Clippy.
- [ ] Completed: throttle and fold, key set, actionable queue, `resume`/`stop`, channel field list, capability hints (the remaining #518 items).

Trace: R-43 / UC-34 / QAS-35 / DD-229.

### Messenger notice throttle (DD-229) — GitHub #518

- [x] Plan: `messenger/throttle.rs` admits at most ten non-actionable notices a minute per workspace (`messenger-rate.json` in the workspace folder, written atomically, best effort); further notices are counted, logged as `folded`, and reported once as `messenger.folded` ("N more events were not sent…") before the next admitted notice; notices whose catalogue row is actionable are never counted or folded. The per-run duplicate rule (`messenger-sent`) is unchanged, so re-entering a state after a retry still notifies (#72).
- [x] Verify: unit tests (ten then fold then one summary; actionable bypass; unwritable folder), `tests/messenger.rs` burst test (twelve plan notices send ten, log two `folded`, then one summary of two before the next), existing messenger tests, i18n contracts, Clippy.
- [ ] Completed: actionable queue beyond 20, `resume`/`stop`, channel field list, capability hints.

Trace: R-43 / UC-34 / QAS-35 / DD-229.

### Messenger conversation: raw message contract (DD-230) — GitHub #519

- [x] Plan: `messenger::Incoming { id, sender, ts, thread, text }` and `Channel::fetch_messages` (default: refused); Slack returns `conversations.history` user messages (bots, edits and anonymous items dropped, `thread_ts` kept) and the company relay returns messages that carry an HMAC over `id|sender|thread|text`, so the sender is authenticated by the transport. `Settings` gains `conversation` (default off) and `talkers` (default empty), read from older files unchanged. Both channels declare the conversation capability. Nothing is polled yet.
- [x] Verify: `tests/messenger_incoming.rs` (Slack filtering and thread, relay signature over id, sender, thread and text with tampered, forged-sender and wrong-key items refused, defaults and old-file compatibility), `tests/messenger_channels.rs`, the existing messenger and settings tests, Clippy.
- [ ] Completed: conversation core and limits, worker and chat hand-off, settings dialog, manuals.

Trace: R-43 / UC-35 / QAS-36 / DD-230.

### Messenger conversation: core and limits (DD-230) — GitHub #519

- [x] Plan: `messenger::conversation` decides every raw message in a fixed order: already handled, conversation off, an exact `allow|deny CODE` reply (left to the decision path), sender not a talker (approvers are not talkers), empty, over 2,000 characters, over 6 turns in 10 minutes per sender, queue of 5 full, otherwise queued. Rejections carry a catalogue message id so the sender gets a short reply; one message is handed to the coordinator chat at a time; the operator turn names the sender and marks the text untrusted; answers are cut into at most three messages of 3,000 characters. The remembered inbox (cursor, 500 seen ids, queue, turn times, message in flight) is plain data for the worker.
- [x] Verify: `tests/unit/messenger_conversation.rs` (queue order and single hand-off, injection and authorization fixtures, disabled settings, every limit, bounded seen ids, answer splitting), Clippy, the message catalogue tests.
- [ ] Completed: worker and chat hand-off, settings dialog, manuals.

Trace: R-43 / UC-35 / QAS-36 / DD-230.

### Messenger conversation: desktop worker and chat hand-off (DD-230) — GitHub #519

- [x] Plan: while the desktop runs and the conversation is on, each request tick does at most one step: post the finished answer (split in at most three messages), hand the next queued message to the read-only coordinator chat as an untrusted operator turn (never while another chat answers), or start a poll on one short-lived thread (30 s while a conversation is going on, 120 s idle; `AGENTCONDUCTOR_MESSENGER_POLL_SECONDS` only for tests). The first poll only learns where the channel stands, so earlier history is not answered; rejections and queue places are answered with catalogue messages; the inbox (`messenger-conversation.json`) survives restarts; nothing polls while the desktop is closed.
- [x] Verify: `tests/unit/messenger_talk.rs` (first poll, acknowledgement, rejection, interval, persistence), `tests/messenger_conversation_flow.rs` (fake Slack and coordinator: a talker's question is answered in the channel, a stranger and the history are ignored, the prompt marks the text untrusted), Clippy.
- [x] Settings and docs: the messenger dialog has the conversation toggle and the talkers list with a hint; the one identity sanitizer (`clear_shared_authority`) also clears `conversation` and `talkers` on export and import; EN and KO manuals and the CHANGELOG describe it.
- [ ] Completed: merged to main; 0.1.60 backport on request.

Trace: R-43 / UC-35 / QAS-36 / DD-230.

### Messenger decisions: announce queue beyond twenty (DD-229) — GitHub #518

- [x] Plan: at most 20 announced tool requests wait for an answer; further pending requests keep their place and are announced, one per freed slot, on the next poll. A request that is no longer pending at its turn is never announced. Request lifetime still starts at creation (DD-32); a later change may start it at delivery.
- [x] Verify: `tests/messenger_inbound.rs` (22 pending: 20 announced, none more while full, a denial frees exactly one slot), Clippy.
- [ ] Completed: merged to main; 0.1.60 backport on request.

Trace: R-43 / UC-34 / QAS-35 / DD-229.

### 300-line limit: release smoke split — GitHub #472

- [x] Plan: `src/release_smoke.rs` (453 lines) keeps `run_smoke` and the command helpers (152); package validation moves to `release_smoke/package.rs` (75) and the end-to-end workflow case to `release_smoke/workflow.rs` (243). Behavior and the public API (`validate_package`, `ValidatedPackage`, `run_smoke`) are unchanged.
- [x] Verify: `tests/release_smoke.rs`, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472.

Trace: R-35 / DD-41.

### 300-line limit: cooperative directives split — GitHub #472

- [x] Plan: `src/cooperative.rs` (436 lines) keeps the public operations (`worker_address`, `issue`, `poll`, `exit_directive`, `acknowledge`) at 227 lines; the persisted shapes move to `cooperative/types.rs` (69) and the transaction helpers to `cooperative/ledger.rs` (156). Public paths (`cooperative::Directive`, `Address`, `State`, …) and behavior are unchanged.
- [x] Verify: `tests/cooperative*.rs`, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472.

Trace: R-35 / DD-37 / DD-41.

### 300-line limit: protocol decoder split — GitHub #472

- [x] Plan: `src/protocol.rs` (374 lines) keeps the `Decoder` (258); the protocol, provider and event shapes move to `protocol/types.rs` (44) and the line classifiers (Codex reconnect notices, `acio.event/1` kinds, excerpts, refusals) to `protocol/classify.rs` (81). Public paths and behavior are unchanged.
- [x] Verify: `tests/protocol.rs`, `acio_runtime`, `custom_cli_denials`, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472.

Trace: R-35 / DD-37 / DD-41.

### 300-line limit: memory client split — GitHub #472

- [x] Plan: `src/memory/client.rs` (393 lines) keeps the `Client` (237); HTTP response framing (headers, bounded reads, chunked bodies) moves to `memory/client/http.rs` (121) and the bounded secret files to `memory/client/secret.rs` (50). Public paths and behavior are unchanged.
- [x] Verify: `tests/memory.rs`, `memory_transport`, the client unit tests, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472.

Trace: R-35 / DD-37 / DD-41.

### Step card scroll, check rows and the Codex logo — GitHub #543, #544, #545

- [x] Plan: the step cards scroll inside the card (header and footer sticky, margins painted so nothing shows through), the main area no longer scrolls; `.check-row input` stops growing; the white tile path of the Codex logo is hidden in the app and in the approved mock together.
- [x] Verify: `tests/step_card_css.rs`, browser check of the scroll and the label offsets, `design_parity` (both themes), Clippy.
- [ ] Completed: merged to main; #544 is also backported to 0.1.60.

Trace: UI387-R5 / R-52 / DD-41.

### Popup focus ring — GitHub #546

- [x] Plan: `showModal()` marks the dialog `quiet-focus`: the automatically focused control keeps the focus (confirmation dialogs still focus Cancel) but shows no ring until the first key press inside the dialog or until it closes. One script (`dialog_focus.js`) in the Workspace and Room documents.
- [x] Verify: `tests/dialog_focus_css.rs`, `planning_confirmation_browser.cjs` (Cancel stays focused), browser check (Messenger dialog, Goal list panel, Settings, Update: no ring until a key is pressed), Clippy.
- [ ] Completed: merged to main; backported to 0.1.60 with #544.

Trace: UI387-R5 / R-52 / DD-41.

### 300-line limit: coordinator arguments split — GitHub #472

- [x] Plan: `src/coordinator.rs` (351 lines) keeps the verdict/proposal types and the JSON runners (266); the read-only and planning argument builders move to `coordinator/args.rs` (88). Public paths and behavior are unchanged.
- [x] Verify: `custom_cli_denials`, `acio_runtime`, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472.

Trace: R-35 / DD-37 / DD-41.

### 300-line limit: release package split — GitHub #472

- [x] Plan: `src/release_package.rs` (395 lines) keeps assembly and the package writer (about 280); the third-party notice text moves to `release_package/notice.rs` (25) and the file, version and checksum helpers to `release_package/files.rs` (100). Public paths and behavior are unchanged.
- [x] Verify: `tests/release_package.rs`, the unit tests, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472.

Trace: R-35 / DD-37 / DD-41.

### 300-line limit: model catalog commands split — GitHub #472

- [x] Plan: `src/commands/sessions_review.rs` (339 lines) keeps the session and review commands (285); `models-discover` and `catalog-import` move to `commands/models.rs` (61) and are dispatched from `main.rs` before it. Command names, arguments and output are unchanged.
- [x] Verify: `model_catalogs`, `models`, `fallback_models`, `review`, `cli_io`, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472.

Trace: R-35 / DD-37 / DD-41.

### 300-line limit: tool context split — GitHub #472

- [x] Plan: `src/workflow/permissions.rs` (336 lines) keeps the tool decision, live decision, knowledge acceptance and refresh (168); the evidence derivation and verification (`tool_context`, `verify_tool_context`) move to `workflow/tool_context.rs` (169). Public paths are unchanged.
- [x] Verify: `tool_context`, `live_tool_decision`, `activity_tool`, `source_layout`, `architecture_trace`, Clippy.
- [ ] Completed: merged to main; other files over 300 lines remain under #472 (the native UI probe, quota terminal, test support and room.js lines).

Trace: R-35 / DD-37 / DD-41.

### Step-tab group labels — GitHub #558

- [x] Plan: each step-tab group (`.tabs-group-name`) shows its name (준비 / 실행 / 마무리) to the right of its icon in the app and in the approved mock, with identical rules and a `step-group-label` design-parity entry.
- [x] Verify: design parity light and dark with 0 differences, `architecture_trace`, `source_layout`.
- [ ] Completed: PR open.

Trace: UI387-R5 / R-52 / DD-41.

### Source policy clarification — GitHub #472

- [x] Plan and task: restore the user-required 300-line target and bug-first priority to the goal and architecture documents.
- [x] Verify: the existing 500-line gate is described as transitional; no global compliance claim is made.
- [ ] Complete: validate architecture references, merge this documentation unit, then finish the remaining splits and change the gate.

Trace: R-35 / BG-05 / SF-12 / QAS-12 / DD-41.

Trace: R-43 / UC-34 / UC-35 / DD-229 / DD-230.

### Save role changes in step 2 and one-row Goal sources — GitHub #564, #560

- [x] Plan: step 2 gets a Save button; `Request::Save` re-assigns a ready plan's tasks through `roles::reassign` (deleted or no-longer-allowed agent -> the role's first agent, its pinned model or none) and keeps the plan, falling back to the old discard rule when a task has no role; prompt optimization joins the Jira, Confluence and preview buttons on one row. Released line: #567; ported to `main` here (#565, #566).
- [x] Verify: `role_rules` (reassign test), `optimize_ui`, `startup_optimize`, `goal_sources_ui`, `optimize_runtime.cjs`; the assembled page in Chrome at 1280px shows the four source buttons on one row and Save beside Generate plan.
- [ ] Completed: merged on `release/0.1.x` (#567) and ported to `main`; tag with 0.1.61 / 0.2.0 only when the user asks.

Trace: R-47 / UC-34 / DD-55.

### Footer worktree and branch identity — GitHub #562

- [x] Plan: the snapshot gains `repository_identity` (folder name, path, branch read from `.git/HEAD` or a linked worktree's `gitdir:` pointer without running git); `status_repository.js` renders the mock's `.status-repository` (folder and branch icons, path/branch titles) in both footers next to a status dot; parity entries `status-dot`, `status-repository`, `status-worktree`, `status-branch` use the mock's sample values through the simulator.
- [x] Verify: `repository_identity` test, `i18n_contracts`, `messages`, `source_layout`, design parity light/dark 1280 and light 840 with 0 differences (32 entries each).
- [ ] Completed: PR open; closes #562.

Trace: R-210 / UC-202 / DD-222.

### Right task-details panel matches the design — GitHub #561

- [x] Plan: parity entries `inspector-panel`, `inspector-heading`, `inspector-heading-box`, `inspector-context`, `inspector-section-title`, `inspector-section` compare the mock's `#task-inspector-panel` with the app's `.inspector` opened on step 4; the app gets the mock's width, surface, padding, heading, a context line (`room.inspector_empty` before a plan) and section titles/wording; at 700-850px the panel stays a docked third column like the mock.
- [x] Verify: design parity light/dark at 1280 and 840 (171 elements, 0 differences), `inspector_fold_runtime.cjs`, room runtime tests, `i18n_contracts`, `messages`, `source_layout`, `architecture_trace`.
- [ ] Remaining in #561: the mock's per-task content (instruction, dependency and test command lines, resume scheduling copy) is not in the app's sections; tracked in #563.
- [ ] Completed: PR open; #561 closes with it.

Trace: R-210 / UC-202 / DD-222.

### Claude usage lookup gives up an unreadable screen early — GitHub #568

- [x] Plan: after `/usage` is sent, a screen that parses to no capacity windows and then stays silent for min(wait/4, 20 s) ends the query with the unread reason and the sign-in hint (macOS and Windows collectors); the three-minute limit still applies to a CLI that never answers. Finding: on this Mac the terminal `claude` is signed out (`claude auth status` -> loggedIn false), and an app started from a Claude Code session inherits a session environment that shows API billing, so the lookup waited the full 180 s with the refresh icon spinning.
- [x] Verify: `claude_wait` (new fast-fail case under 30 s), `claude_quota`, `claude_usage`, Clippy; the Windows branch is compiled by CI only.
- [ ] Completed: merged on `main` and `release/0.1.x` (0.1.61).

Trace: R-201 / QAS-199 / DD-94.

### Design census: dialogs — GitHub #563

- [x] Plan: parity entries `dialog-delete-goal`, `dialog-close-run`, `dialog-goal-result`, `dialog-profile-edit` (box) and their titles compare the mock's dialogs with the app's `start-delete-goal`, `start-close-dialog`, `result-dialog` and `start-agent-dialog`; the app's global dialog box becomes the mock's 24px/12px/700 and the three dialogs with their own sizes follow.
- [x] Verify: design parity light/dark at 1280 and 840 (178 elements; one 0.01% `about-dialog` raster difference in the dark 840 run is the known #482 flake: 0 differences in 3 isolated reruns with and without this change), the full Node UI suite.
- [ ] Remaining in #563: views #5 #6 #7 #9, app menu, workspace overview, coordinator chat, settings, assignment menu, task-detail content.
Trace: R-210 / UC-202 / DD-222.

### Design census: Roles and Plan view cards — GitHub #563

- [x] Plan: parity entries `view-card-*`, `view-title-*`, `view-eyebrow-*` for the mock's views #1 (Agent roles) and #2 (Plan review) against the app's step cards; the app's non-Workspace step cards take the mock's 20/24 padding (sticky header/footer offsets follow) and the 11.5px eyebrow.
- [x] Verify: design parity light/dark at 1280 and 840 (177 elements, 0 differences), the full Node UI suite (`node_runtime`).
- [ ] Remaining in #563: views #5 permission denied, #6 verify, #7 review/merge, #9 new Goal; app menu, workspace overview, coordinator chat, settings, assignment menu, profile edit, close-run, delete-goal and goal-result dialogs; task-detail content.

Trace: R-210 / UC-202 / DD-222.

### Design census: slide-over panels — GitHub #563

- [x] Plan: parity entries `panel-settings`, `panel-chat`, `panel-goals` compare the mock's `#settings-panel`, `#coordinator-chat-panel` and `#workspace-overview` (width, padding, background, left rule) with the app's `start-settings`, `start-chat` and `start-goals`; the Goal list becomes 730px and the chat panel 460px/24px.
- [x] Verify: design parity light/dark at 1280 and 840 (180 elements, 0 differences), the full Node UI suite; the Goal list opened in the simulator at 1280px shows the wider panel.
- [ ] Remaining in #563: views #5 #6 #7 #9, app menu popup, assignment menu, task-detail content.

Trace: R-210 / UC-202 / DD-222.

### Design census: application menu popup — GitHub #563

- [x] Plan: parity entries `app-menu-box` and `app-menu-item` compare the mock's `#app-menu` with the app's menu popup (radius, padding, row height, font); the item inventory stays the app's (design `behavior.md`: the mock's short menu is illustrative).
- [x] Verify: design parity light/dark at 1280 and 840 (189 elements, 0 differences), the full Node UI suite.
- [ ] Remaining in #563: tracked as #579-#585.

Trace: R-210 / UC-202 / DD-222.

### Step footer buttons share one size — GitHub #579

- [x] Plan: user report 2026-11-09 (buttons differed per tab); one rule for every `.startup-actions` / `.startup-review-footer` button of a step card; parity entries `footer-button-{p,q}-{workspace,roles,plan}` compare height, padding, font size and radius with the mock's `.actions .btn`, and `footer-buttons-one-size-*` assert that every footer button of the tab is 34px high (red before the rule: 37.5/39.5px).
- [x] Verify: design parity light/dark at 1280 and 840 (198 elements, 0 differences), the full Node UI suite.
- [ ] Completed: PR merged; closes #579.

Trace: R-210 / UC-202 / DD-222.

### Claude usage lookup drops inherited session markers — GitHub #585

- [x] Plan: `session_env::is_session_marker` (CLAUDECODE, CLAUDE_AGENT_SDK*, CLAUDE_CODE_* except names with TOKEN, KEY, USE_, PROXY, CERT or CONFIG) is removed from the environment of the usage-lookup `claude` before the profile's own environment is applied, on macOS and Windows; follow-up of #568.
- [x] Verify: `claude_session_env` (fake CLI reports "not logged in" when it sees a marker or misses the OAuth token; red without the filter), `claude_wait`, `source_layout`, Clippy; the Windows branch is compiled by CI only. Port to `release/0.1.x` for 0.1.61.
- [ ] Completed: merged on `main` and `release/0.1.x`.

Trace: R-201 / QAS-199 / DD-94.

### End-to-end test: saving roles keeps and re-assigns a ready plan — GitHub #582

- [x] Plan: `workspace_saves_valid_rules_and_passes_them_to_planning` generates a ready plan, saves new roles through `Request::Save` and asserts the plan is kept, every task follows the saved roles and the reviewed digest changes (red when the reassign path is disabled).
- [x] Verify: `role_rules`, `source_layout`, `architecture_trace`.
- [ ] Completed: merged on `main`; closes #582.

Trace: R-47 / UC-34 / DD-55.

### Footer left text matches the design — GitHub #583

- [x] Plan: the Workspace footer's idle text uses `room.connected_local_run` (the Agent Room footer already did) instead of "Local workspace · <path>"; the in-progress and stale texts stay; parity assertion `status-text` pins the idle text.
- [x] Verify: design parity light/dark at 1280 and 840, the full Node UI suite, `i18n_contracts`, `messages`.
- [ ] Completed: merged on `main`; closes #583.

Trace: R-210 / UC-202 / DD-222.

### Task-details content: instruction, dependencies, test command — GitHub #581

- [x] Plan: the inspector's ownership section gains `#task-instruction`, `.task-facts` (dependencies, test command) filled from the plan task (`prompt`, `depends_on`, `test_command`); parity entries `inspector-instruction`, `inspector-facts`, `inspector-fact-label` compare them with the mock's `data-detail-field` lines. The mock's restriction/tools/tokens lines already exist as the availability, tool-request and metrics sections.
- [x] Verify: parity entries, a simulator DOM check (instruction, "없음", test command), design parity light/dark at 1280 and 840, the full Node UI suite.
- [ ] Completed: merged on `main`; closes #581.

Trace: R-210 / UC-202 / DD-222.


### Agent Room task card — GitHub #580

- [x] Plan: the Room's session heading through the run controls are wrapped in `section.room-card` (the mock's `.main>.card` look: surface, 1px line, radius 0 0 12px 12px, 20/24 padding) and placed under the step tabs by `acStepper.place`; the head is the mock's cardhead (eyebrow `room.step_4_run_tasks_selected_task`, task summary, "agent · id · first path", status tag). Parity entries `room-card-card`, `-eyebrow`, `-title`, `-meta`.
- [x] Verify: parity entries, design parity light/dark at 1280 and 840, the full Node UI suite, `i18n_contracts`, `messages`.
- [ ] Completed: merged on `main`; closes #580.

Trace: R-210 / UC-202 / DD-222.

### Verify step card — GitHub #597

- [x] Plan: the coordinator view (step 5, the "통합 검증" session) gets the mock's verify head (`room.step_5_run_verify`, `room.verify_title`, `room.verify_intro`) and `#verify-rows`, one `.verify-row` per task (glyph, task summary, `test_command`, result from `report.tests`) rendered by `verifyRows` in `room_activity.js`; parity entries `verify-card-eyebrow/title/row/row-title/row-glyph`. The composer and run controls stay as the Room's real actions; the mock's footer note and waiting button are not added.
- [x] Verify: parity entries, design parity light/dark at 1280 and 840, the full Node UI suite, `i18n_contracts`, `messages`, `source_layout`, `architecture_trace`.
- [ ] Completed: merged on `main`; closes #597.

Trace: R-210 / UC-202 / DD-222.

### Review and merge card — GitHub #598

- [x] Plan: the stage of `waiting_approval`/`rejected` is now `merge` (step 6); in the coordinator view `reviewSummary` (`room_activity.js`) fills `#review-summary` above the view tabs from the evidence packet (`acResultView.files/tests`): changed files, integration tests `n/m`, a derived recommendation (all tests pass and no error), and the file list with +/− counts; the evidence is loaded when the run waits for approval. Head keys `room.step_6_review_merge`, `room.review_title`, `room.review_intro`. Parity entries `review-card-*`. The mock's footer (Reject / Request change / Review changes) maps to the Room's existing approve/reject and review controls.
- [x] Verify: parity entries, design parity light/dark at 1280 and 840, the full Node UI suite, `i18n_contracts`, `messages`, `source_layout`, `architecture_trace`.
- [ ] Completed: merged on `main`; closes #598.

Trace: R-210 / UC-202 / DD-222.

### Task stop reason: tool request wait and permission denied — GitHub #599

- [x] Plan: `#task-notice` under the task card head, filled by `renderNotice` (`room_activity.js`) for the selected task: a `.warn` block when a pending tool request belongs to the task (requested command from `toolSummary`, "the coordinator could not decide, so it asks a person") and an `.err` block when its status is `permission_denied` (the recorded error and the number of tasks that depend on it); hidden otherwise and in the coordinator view. Parity entries `task-notice-wait/denied` (+ `-title`).
- [x] Verify: parity entries, design parity light/dark at 1280 and 840, the full Node UI suite, `i18n_contracts`, `messages`, `source_layout`, `architecture_trace`.
- [ ] Completed: merged on `main`; closes #599.

Trace: R-210 / UC-202 / DD-222.

### New Goal state on the Workspace step — GitHub #600

- [x] Plan: `renderGoals` (`startup.js`) derives `fresh` (no active Goal, empty goal text, other Goals exist) and binds the head state (`startup.new_goal_pill`) and the footer note `#start-save-note` (`startup.new_goal_note`, else `startup.save_note`); parity assertions `new-goal-state` and `new-goal-state-default` pin both states (mock view #10 shows the same card as view #1 with the "새 목표" pill and note).
- [x] Verify: the two assertions, design parity light/dark at 1280 and 840, the full Node UI suite, `i18n_contracts`, `messages`, `source_layout`, `architecture_trace`.
- [ ] Completed: merged on `main`; closes #600.

Trace: R-210 / UC-202 / DD-222.

### Main CI red after the Room card work — GitHub #609

- [x] Plan: `--dot-wait` token in both theme sets (replaces the literal in `startup.css`); `inspector_model.cjs` takes the task id from `#selected-task`'s meta line; parity: title/meta height keys dropped, the footer one-size assertion allows 1.5 px, `tolerance: 0.002` on the text-heavy pixel entries (about-dialog, status-*).
- [x] Verify: `choice_controls`, `interface_theme`, `design_parity` (all four theme/width combinations) pass locally on macOS.
- [ ] Completed: merged on `main`; closes #609.

Trace: R-210 / UC-202 / DD-222.

### Assignment menu parity — GitHub #605

- [x] Plan: the app's choice popup (`.ac-choice-menu`, `anchored_select.js`) already is the mock's `#assignment-menu`; parity entries `assignment-menu-box`, `-heading`, `-option` open both popups and compare box, heading and option styles (no app change).
- [x] Verify: the three entries in light/dark at 1280 and 840, `architecture_trace`, `messages`.
- [ ] Completed: merged on `main`; closes #605.

Trace: R-210 / UC-202 / DD-222.

### Activity rows like the mock — GitHub #607

- [x] Plan: `event()` (`room.js`) renders `code.event-seq` first (number or range), then `.event-body` (title, detail), without the dot marker; CSS makes `.event` the mock's `.ev` grid (62px column, 11px padding, bottom rule); the thinking row gets the detail `room.thinking_quiet`. Parity entries `activity-row/number/title/detail` compare the mock's `.ev.th` with `.event.muted`. The mock's 상세 tab is the right-hand task-details panel in the app (#561/#581) and is not duplicated.
- [x] Verify: parity entries, design parity light/dark at 1280 and 840, the full Node UI suite, `i18n_contracts`, `messages`, `source_layout`, `architecture_trace`.
- [ ] Completed: merged on `main`; closes #607.

Trace: R-210 / UC-202 / DD-222.

### Conflict markers in tracked files — GitHub #614

- [x] Plan: `tests/design_parity/spec.cjs` loses the leftover markers (both entries kept); `tests/no_conflict_markers.rs` scans `git ls-files` for lines starting with the seven-character markers.
- [x] Verify: `node_runtime`, `design_parity` (four combinations), `choice_controls`, `interface_theme`, `no_conflict_markers`, `source_layout`, Clippy.
- [ ] Completed: merged on `main`; closes #614.

Trace: R-210 / UC-202 / DD-222.

### Capitalised English Workspace page title — GitHub #617

- [x] Plan: `pageTitle()` (`startup.js`) uses `startup.workspace_settings_5ebc59` ("Workspace settings") instead of the mid-sentence phrase `startup.workspace_settings`; Korean text is unchanged.
- [x] Verify: the full Node UI suite, `i18n_contracts`, `messages`, `architecture_trace`, `choice_controls`, `interface_theme`.
- [ ] Completed: merged on `main`; closes #617.

Trace: R-210 / UC-202 / DD-222.

### Room card tab area keeps a minimum height — GitHub #619

- [x] Plan: `.room-card .view{min-height:160px}` (was 0, #580) so the tab content never collapses; the card already scrolls (`overflow:auto`).
- [x] Verify: a recapture of the review step at 1280×892 (live demo run), the full Node UI suite, `design_parity` (four combinations), `choice_controls`, `interface_theme`.
- [ ] Completed: merged on `main`; closes #619.

Trace: R-210 / UC-202 / DD-222.

### English Stop run glyph — GitHub #621

- [x] Plan: `room.stop_run_f450de` (en) loses its leading "■"; the stop icon is added by `action_icons.js` (as in Korean).
- [x] Verify: `i18n_contracts`, `messages`, the Node UI suite, a live-demo recapture of the Room.
- [ ] Completed: merged on `main`; closes #621.

Trace: R-210 / UC-202 / DD-222.

### Plain-text lines from built-in CLIs — GitHub #624

- [x] Plan: `Decoder` (`protocol.rs`) keeps a non-JSON line (or non-object JSON) from Claude, Codex and OpenCode as an `EventKind::Warning` text event instead of an error that stopped the worker's read loop (which also lost the session id and result behind it, so Resume could not work, #625); a refusal-like line is still an `Error`, custom profiles keep `on_invalid_json`; the worker quotes the CLI's plain output when the task then fails or has no result (`worker.rs`).
- [x] Verify: `protocol` (new cases), `custom_cli_denials`, `native_claude`, `native_codex`, `native_opencode`, `cooperative_worker`, `acio_runtime`, `workflow`, `source_layout`, Clippy.
- [ ] Completed: merged on `main`; closes #624. #625 stays open until the user confirms Resume.

Trace: R-210 / UC-202 / DD-222.

### Resume from a failed run — GitHub #625

- [x] Plan: `resume_inner` (`workflow/recovery/resume.rs`) treats a manual Resume of a `failed` run as a restart: failed tasks become `pending` (work and session id kept), `review_round` and the review error are cleared so the repair rounds (DD-132) run again, and a run whose tasks are all completed re-runs its integration verification; the UI maps Resume on a failed run to `resume-due` (an out-of-scope failure still points to scope recovery). A `fail_once_agent` test fixture fails each task's first attempt.
- [x] Verify: `workflow_resume_failed` (failed task, failed verification), `ui_failed_resume`, `workflow`, `cli_workflow`, `availability_*`, `scope_recovery`, `i18n_contracts`, `messages`, Clippy.
- [ ] Completed: merged on `main`; #625 stays open until the user confirms Resume.

Trace: R-210 / UC-202 / DD-222.

### 0.2.0 beta pre-release — GitHub #428

- [x] Plan: the release workflow publishes a tag with a `-` suffix (`v0.2.0-Beta1`) with `--prerelease`, so GitHub's "latest" and the in-app updater (which reads `releases/latest`) keep offering the stable 0.1.61; the package version stays 0.2.0 and the CHANGELOG section is `v0.2.0-Beta1`. CHANGELOG on `main` gains the `v0.1.61` section (#524).
- [x] Verify: `release_notes` (workflow contract), `release_docs`, `public_docs`, `release_package`, `manual_renderer`, `release notes v0.2.0-beta.1`, `scripts/check_screenshots.py`.
- [ ] Completed: tagged `v0.2.0-Beta1` after the full suite on the release commit.

Trace: R-210 / UC-202 / DD-222.

### Conversation transfer on fallback — GitHub #639

- [x] Plan: `invocation.session.export` in `acio.agent/1` (`file`: a store file ending with `{session_id}` below `{home}`-relative root; `command`: the profile's executable with an argv) is the data form of the CLI's `/export`. `conversation::export` reads it, `flatten` keeps `role: text` of user/assistant turns only (no tool calls, tool output or reasoning; 32 KiB of the newest turns), and `transfer_role` appends it to the handoff as "Previous conversation", an untrusted record; the next agent starts a new provider session (DD-43). Presets: Claude `~/.claude/projects`, Codex `~/.codex/sessions`, OpenCode `session export`. `"export": null` in a profile's agent settings turns it off.
- [x] Verify: `conversation_fallback` (flattening, Claude/Codex stores, OpenCode command, opt-out, reassignment end to end), a check on real Claude and Codex transcripts, the preset schema tests, `role_fallback_runtime`, `fallback`, Clippy.
- [ ] Completed: merged on `main` for the 0.2.0 beta; closes #639.
### Nothing to resume, blocked review choices, built-in refusals — GitHub #637

- [x] Plan: `resume_blocker` (`workflow/recovery/resume.rs`) names the first task that is not completed (or the run state) when Resume would start nothing, and the controller returns "Nothing to resume: task X is <status>" (en/ko). A review with verdict `blocked` and no revisions (`latest_review`) is retried by Resume like a failed run, and the task notice (`room_activity.js`) offers Retry and Reassign an agent. A refusal sentence from Claude Code, Codex or OpenCode is decoded as an error event with `denied: true`; the worker ends the task as `permission_denied`.
- [x] Verify: `protocol`, `workflow_resume_failed`, `workflow_builtin_denial`, `ui_failed_resume`, `blocked_review_notice_runtime.cjs`, the Node UI suite, `i18n_contracts`, `messages`, `interface_theme`, `choice_controls`, `design_parity`, Clippy.
- [ ] Completed: merged on `main`; closes #637.

Trace: R-210 / UC-202 / DD-222.

### A restricted role moves to its due fallback before later roles start — GitHub #687

- [x] Plan: the scheduler applies due reviewed fallbacks at the top of each iteration while nothing runs (so always before the first launch), keeping the transfer's quiescence rule; the original five-hour gate was later superseded by #925 so a short or unknown quota reset also uses reviewed alternative capacity.
- [x] Verify: `a_restricted_first_role_with_a_due_fallback_moves_before_later_roles_start` (a real repository fixture: the first role moves, the second is untouched, a reset inside the horizon keeps waiting); lib tests and every fallback / availability integration test pass; the real run's audit trail named the cause (`handoff` recorded only after the other task finished).
- [ ] Completed: merged on `main`; closes #687.

Trace: R-210 / UC-202 / DD-222.

### Brand marks keep their own gradient ids — GitHub #697

- [x] Plan: `acBrandAvatar` renames the ids inside each cloned mark (and the `url(#id)` references) with a per-copy counter, because duplicated ids made `url(#id)` resolve to the first copy and a hidden or removed first copy blanked the Codex mark.
- [x] Verify: `tests/brand_avatar_ids.cjs` (fails on the old code with duplicated ids, passes now); `brand_avatar`-related Rust tests.
- [ ] Completed: merged on `main`; closes #697.

Trace: R-210 / UC-202 / DD-222.

### Refresh arrow spins alone — GitHub #647

- [x] Plan: the popup's refresh button holds the arrow in `span.usage-glyph`; `.usage-refresh.refreshing .usage-glyph` carries the spin animation instead of the button.
- [x] Verify: the Node UI suite, `interface_theme`, `choice_controls`, a live render of the popup while busy.
- [ ] Completed: merged on `main`; closes #647.

Trace: R-210 / UC-202 / DD-222.

### UI requests never wait forever on the job slot — GitHub #691

- [x] Plan: `Controller::lock_job` takes the job slot through `bounded_lock::lock_within` (`try_lock` with a three-second deadline) (poll, action and the automatic resume use it); `busy()` keeps counting an unreadable slot as busy; the goal-change check clones the open controller and releases the room's lock before `busy()`.
- [x] Verify: `tests/bounded_lock.rs` (a held lock fails after the deadline, a poisoned lock is reported); `source_layout`; the root cause of the frozen window (which thread held the slot) is still open on #691.
- [ ] Completed: merged on `main`; relates to #691 (stays open until the holder is found).

Trace: R-210 / UC-202 / DD-222.

### About dialog uses the app icon and the transparent Codex mark — GitHub #656

- [x] Plan: `about.html` embeds the titlebar's app icon (`img.about-mark`, 44px) in place of the text tile; `about.css` hides the logos' `path[fill="#fff"]` square like the agent card does; the approved mock (`preview.html`/`preview.css`) and its manifest hashes follow.
- [x] Verify: the Node UI suite and a live render of the dialog header.
- [ ] Completed: merged on `main`; closes #656.

Trace: R-210 / UC-202 / DD-222.

### Coordinator chat names a usage limit — GitHub #664

- [x] Plan: `chatFailure` in `src/ui/chat.js` recognises a usage-limit or rate-limit error from the CLI output, reads its reset time ("try again at …") and shows `startup.chat_quota_error` (with `startup.chat_quota_resets`) that points at choosing another coordinator in Agent roles; other failures keep `startup.chat_error`.
- [x] Verify: `tests/chat_quota_error.cjs` (the real Codex output, no reset time, other errors), `chat_runtime.cjs`, `messages`, `i18n_contracts`, `chat_ui`.
- [ ] Completed: merged on `main`; closes #664.

Trace: R-210 / UC-202 / DD-222.

### English agent card tool row stays on one line — GitHub #654

- [x] Plan: `html[lang=en]` rules in `startup.css` trim the tool buttons' side padding so the row keeps one line at natural size (Korean metrics stay as approved); the card uses `min-height:144px` so many tags add bottom space; the `Alternate → agent` chip switches to `Alt. → agent` only when it cannot fit its row; every UI label uses the display name from `AC_AGENT_NAMES` (`Claude Code`, `Codex`, `OpenCode`) while ids and CLI stay `claude`.
- [x] Verify: `agent_card_buttons_runtime.cjs` (English, 840/1280, light/dark; fails without the rules), `interface_theme`, the Node UI suite, a screenshot at 1280.
- [ ] Completed: merged on `main`; closes #654.

Trace: R-210 / UC-202 / DD-222.

### Update check channel: stable or beta — GitHub #658

- [x] Plan: `update_channel` (`stable` default, `beta`) is saved beside `update_repository`; stable reads `releases/latest`, beta lists `releases?per_page=30` and takes the highest non-draft version; `update::version` orders `x.y.z-BetaN` below `x.y.z` and ignores a company suffix; the Settings dialog carries the selector and `set_update_settings` saves it.
- [x] Verify: `update_source`, `update` (unit and integration), `i18n_contracts`, `messages`, Clippy, the Node UI suite.
- [ ] Completed: merged on `main`; closes #658.

Trace: R-210 / UC-202 / DD-135.

### The Claude usage probe resolves its executable — GitHub #696

- [x] Plan: `src/quota/terminal.rs` resolves `profile.executable` with `executable::resolve` (Homebrew, `~/.local/bin`, …) and passes the absolute path to `/usr/bin/script`, which otherwise searched the minimal PATH of an app opened from Finder (`script: claude: No such file or directory`, shown as "Claude closed before reporting quota").
- [x] Verify: `tests/quota_resolves_claude.rs`; the failure was read from the run's `stdout.terminal` and the app's PATH (`/usr/bin:/bin:/usr/sbin:/sbin`).
- [ ] Completed: merged on `main`; closes #696.

Trace: R-210 / UC-202 / DD-222.

### The run screen follows the mock without a status box and a Human review rail section — GitHub #704

- [x] Plan: the run banner is hidden unless it has an error, *Fix with feedback*, *Scope review*, the next-step button or an attention note (Resume is in the composer, the state is the pill); the rail's *Human review* section is hidden and *Result* moves beside the pill.
- [x] Verify: `node_runtime`, `choice_controls`, `interface_theme`, `room_task_rows`, parity light 840/1280.
- [ ] Completed: merged on `main`; closes #704.

Trace: R-210 / UC-202 / DD-222.

### Quota refresh updates the quota ring only — GitHub #663

- [x] Plan: `profiles()` in `startup.js` stamps a card rebuild with the profiles, hints, icons, job state and each agent's own catalog job only; the quota state moves to a second stamp that replaces the `.quota-controls` ring in place (`updateQuotaRings`), so a refresh never recreates Edit, Models, remove or move.
- [x] Verify: `quota_ring_isolation_runtime.cjs` (fails without the change: the card controls are replaced by a quota refresh), the Node UI suite, the quota ring and popup parity cells.
- [ ] Completed: merged on `main`; closes #663.

Trace: R-210 / UC-202 / DD-222.

### A finished UI job is recorded outside the job slot — GitHub #694

- [x] Plan: `Controller::poll` reads and updates the in-memory job under the slot and writes the finished job to the run's SQLite database after the slot is released (a busy run database cannot hold the slot).
- [x] Verify: `source_layout`, `architecture_trace`, the UI Rust and Node suites in CI; the live-app stall itself is unreproduced, so #694 stays open until a build with this change runs.
- [ ] Completed: merged on `main`; relates to #694.

Trace: R-210 / UC-202 / DD-222.

### Recapture the documentation screenshots and settle the About logo edges — GitHub #667, #482

- [x] Plan: recapture the workspace screens (light, dark, Korean) and the agent settings dialog from the live demo (`tests/ui_live_bridge.rs`, `AC_LIVE_DEMO=1`, 1280×892) after the agent cards show the Claude Code name; record the Room screens as checked in `screenshots-current.txt`; draw `.about-mono>svg` with `shape-rendering:crispEdges` in `about.css` and the approved mock so the outer edge of the rect-only OpenCode mark is not anti-aliased differently by some macOS runners. The parity browser also starts with `--disable-gpu --force-color-profile=srgb`, so a run's corner anti-aliasing no longer varies by one level between runs; `committed_html_is_generated_from_both_manual_sources` needs the HTML manuals re-rendered after the screens change; `planning_confirmation_browser.cjs` waits for the page before clicking.
- [x] Verify: `scripts/check_screenshots.py` (exit 0), the `about-dialog` parity cell in all four theme/width combinations, the Node UI suite.
- [ ] Completed: merged on `main`; closes #667, related to #482.

Trace: R-200 / UC-188 / DD-212.

### A hung webview test fails by name instead of holding the job — GitHub #669

- [x] Plan: `choice_controls.rs` runs each Node script with a 300-second deadline (kill, then fail naming the script and its output), like `node_runtime.rs`; `cdp.cjs` rejects a DevTools call that gets no answer within 90 seconds, naming the method.
- [x] Verify: `choice_controls` and Clippy pass; the v0.2.0-Beta1 release run showed the failure this prevents (macOS validate cancelled by the 40-minute limit inside this test).
- [ ] Completed: merged on `main`; closes #669.

Trace: R-210 / UC-202 / DD-222.


### The usage popup explains a workspace without a project folder — GitHub #679

- [x] Plan: the folder-less lookup error becomes the shared constant `NO_PROJECT_FOLDER`; the indicator carries `error_code: "no_project_folder"` for it; the popup and the ring treat that code as a state to explain (`startup.quota_needs_folder`, English and Korean), not as a failure; every other error keeps the failure box.
- [x] Verify: `quota_indicators.rs` checks the code and that other errors carry none; `quota_no_folder_runtime.cjs` opens the popup in the simulator for both cases (and fails without the fix).
- [ ] Completed: merged on `main`; closes #679.

Trace: R-210 / UC-202 / DD-222.

### The verification card follows the mock — GitHub #706

- [x] Plan: `room_verify.js` marks the coordinator card while the run verifies (every task completed, state running): no tabs, direction field or status pill, the plan/board events hidden, the footer note with *Stop* and a disabled wait button; the pill says *Verifying* and the heading line counts the integration tests; *Recover* is shown only for interrupted, failed or blocked runs.
- [x] Verify: parity entries `verify-footer-note|stop|wait` and `verify-no-tabs`; `ui_scripts_parse`, `node_runtime`.
- [ ] Completed: merged on `main`; closes #706.

Trace: R-210 / UC-202 / DD-222.

### Collapsible Integration verification rows — GitHub #1159 (0.2.28)

Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / QAS-209 / DD-222.

- [x] Plan: trace verification rendering, Room polling, and the approved Step 5 mock.
- [x] Task: keep one-line summaries, add keyboard-operable details, and join command arguments for display.
- [x] Verify: 640px behavior and all four light/dark 840px/1280px Step 5 design comparisons passed locally.
- [ ] Complete: include the fix in the grouped release validation and refresh affected screenshots.

### Optimize prompt uses the coordinator chosen on the screen — GitHub #680

- [x] Plan: `optimizeUi` captures and saves the draft before `optimize_goal` (the worker reads the saved coordinator), sends the new revision, stops when the save fails, and without a coordinator shows `startup.optimize_coordinator_required` and opens the Workspace step.
- [x] Verify: `optimize_runtime.cjs` checks the order capture → save → request, the missing coordinator and the failed save; the simulator run saves the workspace and starts the rewrite without an error.
- [ ] Completed: merged on `main`; closes #680.

Trace: R-210 / UC-202 / DD-222.


### The plan step heading line — GitHub #708

- [x] Plan: `planHeading()` in `startup.js` fills the goal-info line on the plan step with the position (selected task of the plan) and the coordinator.
- [x] Verify: parity entry `plan-heading-info`; `ui_scripts_parse`, `messages`, `i18n_contracts`.
- [ ] Completed: merged on `main`; closes #708.

Trace: R-210 / UC-202 / DD-222.

### The titlebar actions and the docked inspector match the approved mock — GitHub #673

- [x] Plan: the update icon (the mock's downward arrow) is always in the titlebar and opens the update dialog, accented when an update exists; the right panel toggle is shown on every screen; before a run a docked `#start-inspector` (closed by default, no close button or backdrop, up to 330px / 35% of the window, the `room.inspector_empty` explanation) opens beside the card and independently of the left rail; once a run is open the same toggle drives the Room inspector.
- [x] Verify: parity entries `titlebar-update`, `titlebar-inspector-toggle`, `startup-inspector-open` (width, colour, padding, border; both themes, 840 and 1280) and the app-only `startup-inspector-closed` / `startup-inspector-docked` assertions (closed by default; docked at the window's right edge); the update-icon test and every startup Node test pass.
- [ ] Completed: merged on `main`; closes #673.

Trace: R-210 / UC-202 / DD-222.

### The titlebar holds only the mock's controls — GitHub #677

- [x] Plan: the "← Workspace" and "← Back to run" titlebar buttons are hidden; the stepper already moves between the run and the setup steps in both directions.
- [x] Verify: the app-only parity assertion `titlebar-controls` lists the visible titlebar buttons on the setup steps with a run available (menu, left toggle, Workspace name, update, chat, settings, right toggle).
- [ ] Completed: merged on `main`; closes #677.

Trace: R-210 / UC-202 / DD-222.

### Completed steps show a check mark and the task card tab is named as in the mock — GitHub #678

- [x] Plan: a `done` step shows `✓` (CSS, so every path that marks a step done gets it); the tab formerly named "Diff & tests" is "Changes & tests" / "변경과 테스트"; the manuals and the QAS row use the new name. The activity rows already use the mock's timeline styling (62px time column, bold head, soft text); their content depends on the events a task reports.
- [x] Verify: parity entry `step-done-number` (colour, background, size and a pixel crop; both themes, 840 and 1280); manuals re-rendered.
- [ ] Completed: merged on `main`; closes #678.

Trace: R-210 / UC-202 / DD-222.

### The run screens follow the approved design — GitHub #675, #676

- [x] Plan: `#rail-room` is the mock's outline (head, "Current Phase/Task", "tasks done" and elapsed time from the first task start, the Phase with its description, `outline-task` rows with the agent mark, `T1 summary`, a status badge, the owned paths and a chevron, the hint); `room_rail.js` holds the rail helpers; the goal bar is the Workspace screen's title row with the Goal list, people and a run status pill; the run banner is hidden unless it carries an error, a next step, an action or an attention line; the composer is one direction field above a row of stop, resume, recover (hidden while disabled), the note and Send; the review / tool request shortcuts show only when they apply; `run_screen.css` holds the run rules.
- [x] Verify: parity entries `run-rail-head`, `run-rail-current`, `run-rail-status`, `run-rail-phase`, `run-rail-task`, `run-rail-task-title`, `run-rail-note`, `run-heading` and the updated `task-avatar`, `task-status-tag`, `room-send-button`, `room-stop-button`, `type-scale-room` (247 elements, 0 differences in both themes at 840 and 1280); every Node UI test and the Rust tests that read the UI sources pass.
- [ ] Completed: merged on `main`; closes #675 and #676.

Trace: R-210 / UC-202 / DD-222.

### The Agent roles step copy and role rows follow the mock — GitHub #685 (part 1)

- [x] Plan: step 2's eyebrow, heading, lead and the Fallback / Fallback model column labels use the mock's wording (the stepper tab keeps "Agent roles"); each role is a bordered, rounded row (10/12px padding, 8px radius, 8px gap) under a borderless 11px header row.
- [x] Verify: parity entries `roles-header`, `roles-row`, `roles-name`, `roles-title` (both themes, 840 and 1280); every Node UI test.
- [ ] Completed: the step footer (note, Add role, Save and go to step 3) and the move of plan generation / reading / manual writing to step 3 are open decisions on #685, #686; closes #685 when they are done.

Trace: R-210 / UC-202 / DD-222.

### The plan-review rail is the mock's outline — GitHub #686 (part 1)

- [x] Plan: `acRail.outline(plan, makeAvatar)` builds the outline of the run rail for the plan under review (summary line, review state and "not started", the Phase, `outline-task` rows with agent mark, `T1 summary`, a Planned badge, scope and a chevron, the hint); a row opens its task in the plan card; the rail rules in `run_screen.css` apply to both rails.
- [x] Verify: parity entries `plan-rail-head`, `plan-rail-current`, `plan-rail-status`, `plan-rail-phase`, `plan-rail-task`, `plan-rail-note` with a ready-plan fixture; `rail_tabs_runtime.cjs` checks the outline structure; every Node UI test.
- [ ] Completed: the plan card's task rows, summary line, detail strip and footer are still open on #686 (the app's collapsible task editors and the explicit generate / regenerate flow need a decision); closes #686 when done.

Trace: R-210 / UC-202 / DD-222.

### A tool request is decided in the task card footer — GitHub #684

- [x] Plan: the modal tool dialog is removed; `#tool-decision` (note with the remaining time, Deny, Allow once) replaces the direction field while the shown task has a pending request; a new request brings its task forward once; the card notice keeps the command and a *Raw input* disclosure with the exact request; *Tool requests* in the rail selects the task and scrolls to the footer; Deny and Allow once send `tool_reject` / `tool_approve` with the request id, and Allow once resumes an idle run as before.
- [x] Verify: parity entries `tool-decision-note`, `tool-decision-deny`, `tool-decision-allow` and the assertion `tool-decision-replaces-direction` (no open dialog); `tool_decision_runtime.cjs` checks the notice and raw input, the footer replacing the direction field, the sent actions and the settled state; every Node UI test.
- [ ] Completed: merged on `main`; closes #684.

Trace: R-210 / UC-202 / DD-222.

### The approval-waiting state follows the design and the rail follows it — GitHub #688, #689

- [x] Plan: when a run reaches *waiting for approval* (or approved/rejected) the task list selects the Integration verification row once, so the card shows what is decided; the card shows the heading with the *Waiting for approval* pill, the integration result line under the title (tests passed/failed), the summary and the changed-file list, and a footer with the note, *Reject*, *Request changes* and *Review changes* (*Approve* once the evidence was opened and the candidate can be approved). The tabs, the direction field and the run banner stay behind it until *Review changes* or *Request changes* opens them; every capability remains reachable.
- [x] Verify: `room_follow_focus.cjs` (the follow into the coordinator and its once-only rule); `review_footer_runtime.cjs` (summary-only card, Request changes opens the direction field, Review changes opens the evidence); parity entries `review-footer-note|deny|primary`, `review-heading-info`, `review-card-has-no-tabs`; every Node UI test.
- [ ] Completed: merged on `main`; closes #688, #689.

Trace: R-210 / UC-202 / DD-222.

### Step 3 plan card follows the approved design — GitHub #686

- [x] Plan: `plan_review.js` renders the position line (`Phase 1/1 · Task n/N · title`, owned-path overlap check) and the detail strip of the selected task; clicking a task row selects it; the card heading, intro (task count) and footer (`Regenerate plan` reuses the generate action, `Approve and run`) use the mock's copy; the snapshot id stays visible in the footer; task editing, adding, removing and saving edits stay where they were.
- [x] Verify: parity entries `plan-position`, `plan-footer-note`, `plan-regenerate`, `plan-approve`; `ui_scripts_parse`, `messages`, `i18n_contracts`, `task_profile_ui`, `task_profile_layout`, `source_layout`, `interface_theme`.
- [ ] Completed: merged on `main`; closes #686.

Trace: R-210 / UC-202 / DD-222.

### Step 2 roles footer follows the approved design — GitHub #685

- [x] Plan: the roles step ends with the note, *Add roles* (the former *Suggest defaults*, now in the footer) and *Save and go to step 3* (`#start-roles-next`: saves and shows the plan, or starts plan generation when there is none); *Read plan…* and *Write plan manually* sit under the task list of step 3; `#start-prepare` and `#start-roles-save` stay as hidden buttons so every handler and busy state keeps its element.
- [x] Verify: parity entries `roles-footer-note|add|next`; `folder_workflow`, `plan_size`, `role_rules`, `startup_folder_plan`, `node_runtime`.
- [ ] Completed: merged on `main`; closes #685.

Trace: R-210 / UC-202 / DD-222.

### Matching titlebar panel glyphs — GitHub #868 (0.2.4)

Trace: R-210 / UC-202 / QAS-209 / DD-222.
- [x] Plan: both 32px panel buttons use 18px glyphs from the approved preview; retain existing toggle behavior and accessibility.
- [x] Task: align the right SVG with the left; add independent parity entries for both glyphs.
- [x] Verify: demonstrate the right-glyph mismatch before fixing it, then run both parity entries and shared titlebar runtime checks.
- [x] Completed: reviewed merge, issue closure, knowledge record and branch cleanup.

### Remove redundant menu commands — GitHub #865, #866, #867 (0.2.4)

Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / QAS-209 / DD-222.
- [x] Plan: remove duplicate agent registration, Workspace settings and panel View commands; preserve rail Add, Workspace step and titlebar toggles. Each issue has an owner-codex linked branch; the shared menu changes are validated together.
- [x] Task: remove each duplicate and unused keys/handlers in product and preview; update both manuals.
- [x] Verify: demonstrate old menu expectations fail, then test remaining groups and replacement entry points in Workspace and Room; canonical mock capture and manual generation.
- [x] Completed: reviewed merge, issue closures, knowledge record and branch cleanup.

### Standard GitHub bug reports — GitHub #862 (0.2.4)

Trace: R-216 / BG-171 / SF-204 / UC-208 / FR-210 / NFR-97 / QAS-215 / DDR-63 / DD-231.
- [x] Plan: use the updater repository preference and the default browser's existing GitHub login; standard English issue template; native validated HTTPS URL; no extra authentication or background service.
- [x] Task: implement native draft/open request, shared Help action, localized shared-repository settings text and user documentation.
- [x] Verify: Rust normalization/encoding/preferences/error coverage; Workspace/Room menu runtime tests; local formatting/lint and build checks; manual browser destination check without submitting an issue.
- [x] Completed: reviewed PR with milestone 0.2.4, merged, knowledge asset recorded and temporary artifacts/branch cleaned.

Local evidence: 26 Rust regression tests passed; manual browser-opening test passed separately on macOS. Shared menu checks: 8 × 4 variants. Approved mock: 149 interactions × 4 variants, 72 captures and 28 contrast pairs. Windows browser launching and internal Enterprise authentication are not manually verified.

Integration completion: #864 merged as `c1ffa8d5`; #872 merged as `c0cb1aa0`. The panel-glyph record completes with the merge of PR #871. Final cleanup removes the superseded Codex issue branches after verifying their changes are present on main.

### Readable task text and historical Phase navigation — GitHub #878, #879, #880 (0.2.5)

Trace: R-210 / BG-165 / SF-198 / UC-202 / FR-204 / QAS-209 / DD-222.
- [x] Plan: preserve multiline Goal/log evidence and route historical Phase task selection without mutating current work. All three issues were unowned and labeled owner-codex before editing; separate main-based linked branches record each unit.
- [x] Task #878: apply the approved bounded pre-wrap Goal style and preserve collapsed defaults for new Goals.
- [x] Task #879: render readable structured log text with record boundaries; preserve raw artifacts and scroll bounds.
- [x] Task #880: select the matching historical Phase and show/open the requested task details read-only.
- [x] Verify: demonstrate each regression before its fix; run shared runtime checks, focused design parity, architecture/i18n/manual checks locally.
- [x] Completed: PR #883 merged; #878, #879 and #880 closed; source-fingerprinted wiki recorded.

#878 local evidence: the new-Goal collapse regression failed before the fix; final Goal runtime checks pass9 ×4variants, including standalone shared styling, and expanded-Goal design parity passes4variants. Existing Workspace pre-wrap was already present; the fix centralizes it instead of adding duplicate styling.

#879 local evidence: formatter tests failed before implementation; nested JSON records now render decoded message line breaks while plain/malformed tails, path escapes and source bytes remain unchanged. Actual Task/Coordinator runtime passes7checks ×4variants, including visual row separation, safe text rendering and bounded wrapping/scrolling.

#880 local evidence: Phase4→Phase1 task selection failed before the fix. Final runtime passes7checks ×8 active/completed ×light/dark ×840/1280 variants, including repeated task IDs, expanded historical detail, current editable surface restoration and zero proposal mutation/work launch. Existing Phase picker regression passes.


### Workspace notification save acknowledgement — GitHub #881 (0.2.5)

- [x] Plan: trace R-43 / BG-18 / SF-37 / UC-34 / FR-28 / QAS-66 / DD-79.
- [x] Task: reproduce premature dialog dismissal before persistence acknowledgement.
- [x] Task: retain the draft until save success and show failure inline.
- [x] Verify: delayed/failing/retried/busy saves, opt-in/opt-out, cancellation, restart persistence and import security. Local browser regression covers light/dark; focused Rust tests cover persistence, hostile import, architecture, i18n and generated manuals.
- [x] Completed: PR #884 merged and #881 closed; source-fingerprinted wiki and bilingual manuals updated.

The reported association with updates is not confirmed; the reproducible UI path closes before the native save completes, including a failed save.


### MCP settings shows server registration only — GitHub #882 (0.2.5)

Trace: R-134 / BG-89 / SF-121 / UC-124 / FR-119 / QAS-130 / DD-143.
- [x] Plan: remove duplicate tools text and manual bindings; retain internal compatibility and coordinator auto-selection. Checked owner-claude absence and assigned owner-codex before editing.
- [x] Task: remove obsolete normal controls/handlers/styles/translations in product and approved mock; update public guidance.
- [x] Verify: regression before removal, server discovery/status/error tests, internal configuration round trips and coordinator-selection native tests; canonical mock capture.
- [x] Completed: implementation, local verification, bilingual manuals and source-fingerprinted wiki reviewed. Final merge/closure is tracked by PR #885; completed branch cleanup follows merge.

#882 local evidence: obsolete-control regression failed before removal; registration/discovery/errors/automatic preview and internal-binding round trips pass. Actual MCP settings passes6checks ×4variants. Rust coordinator source selection4tests and source binding compatibility2tests pass; total focused Rust suite25passes. Canonical preview157interactions ×4variants,72captures and34contrast pairs pass.


### Complete approved reference coverage — GitHub #890 (0.2.5)

Trace: R-210 / R-43 / R-134 / UC-202 / UC-34 / UC-124 / QAS-209 / QAS-66 / QAS-130 / DD-222 / DD-79 / DD-143.
- [x] Plan: claim owner-codex after Claude handoff; audit missing states and callers.
- [x] Task: add interaction regressions before reference implementation.
- [x] Task: historical Phase selection, multiline raw logs, pending/failed notification save and MCP parity coverage; real in-flow messenger error correction.
- [x] Verify: canonical165interaction checks x4,80captures and34contrast pairs pass. Full parity baselines:357(light1280),347(dark1280),347(light840),347(dark840). Initial MCP surface/state differences repaired; both affected entries rerun in all4variants pass8/8, with no unresolved differences. Final dark840 full run passes347/347.
- [x] Completed: implementation, reference assets and local checks reviewed; merge/closure tracked by the linked PR and release owner notified.


### Release documentation and public gallery — GitHub #891 (0.2.5)

Trace: R-200 / QAS-209 / DD-212.
- [x] Plan: claim owner-codex; read merged #878–#887 and #893 behavior; coordinate #892 final tags with Claude.
- [x] Task: integrate readable text/history, notification save acknowledgement, MCP import/token hints and persistent per-server catalogs in EN/KO manuals and README.
- [x] Task: refresh7 product-UI sample renders,3 separately labeled approved previews, and both generated HTML manuals. scripts/capture_docs.cjs reproduces the gallery without running real agents.
- [x] Verify: release_docs, public_docs, manual_renderer/manual_menu pass; product UI images inspected and capture targets asserted. Screenshot freshness checked after commit.
- [x] Completed: README/EN/KO source and HTML manuals plus public images reviewed; merge/closure tracked by the linked PR. Final0.2.5 version bump/tag remains with Claude.

### Restore source tags and bound preview coordinator steps — GitHub #898 (0.2.6)

Trace: R-134 / BG-89 / SF-121 / UC-124 / FR-119 / QAS-130 / DD-143.
- [x] Plan: create0.2.6, assign #898 owner-codex, trace display and coordinator paths; user confirms Windows failure after more than2minutes.
- [x] Task: write bracket/Unicode and visible-tag regression tests first.
- [x] Task: restore approved bracketed blue tags and source compatibility.
- [x] Task: inline bounded full schemas/sources, normalize Windows CLI paths, validate/correct real required arguments, and share a five-minute selection/retry deadline.
- [x] Verify: tag runtime5checks x4variants,12focused parity comparisons, canonical168interactions x4/82captures/34contrast, native inline/file-schema/required-argument scenarios, shared deadline/process cleanup and existing MCP/coordinator/i18n/security checks locally. Windows-specific runtime acceptance remains unverified.
- [x] Completed: implementation, source-fingerprinted wiki, manuals and local verification reviewed; merge/closure is tracked by the linked PR, followed by owned temporary/branch cleanup.

#898 diagnosis evidence: user photos identify selection-stage schema Read with an extended Windows path; follow-up confirms Claude rejected it as UNC. Fix both the bounded stdin route and ordinary-path fallback rather than only raising the timeout. Customer identifiers, payloads and private paths are not copied into public artifacts.

#898 caller evidence: getIssue argument names vary by server. A regression starts with an incorrect issueIdOrKey and verifies it never reaches MCP; corrected issueKey/fieldIds/expand are obtained from the discovered schema, not a product-specific field-name guess.

### Align MCP inspect response contract — GitHub #901 (0.2.6)

Trace: R-134 / BG-89 / SF-121 / UC-124 / FR-119 / QAS-130 / DD-143.
- [x] Plan: claim owner-codex, link the issue branch, and trace the screenshot/error to strict Inspect parsing and the generic prompt.
- [x] Task: reproduce arguments:{} rejection before fixing; align action-specific instructions and allow harmless inspection arguments only.
- [x] Verify: local selection-contract and end-to-end preview regressions; preserve schema/write/reference guards.
- [x] Completed: implementation and local verification reviewed, collaboration memory/wiki recorded; merge/closure and branch cleanup are tracked by the linked PR.

#901 evidence: the exact arguments:{} fixture reproduced the reported Korean invalid-selection error before the fix. Six offline preview scenarios now pass, including omitted/null/empty inspect arguments and exactly one final tools/call; strict contract unit tests, MCP read-only/schema guards, architecture/source-layout checks, rustfmt and clippy pass. No real Windows/company-server run or release performed.

### Workspace save and required-state feedback — GitHub #905 / #906 (0.2.6)

Trace: R-134 / R-43 / BG-89 / SF-121 / UC-124 / UC-34 / FR-119 / FR-28 / QAS-130 / QAS-66 / DD-143 / DD-79.
- [x] Plan: claim both issues, coordinate shared MCP source-state lines with Claude; preserve preview/routing ownership.
- [x] Task: update approved mock and add failing save/invalid-state runtime tests.
- [x] Task: implement shared validation/source feedback and plain Save.
- [x] Verify: light/dark narrow/wide runtime and parity, lifecycle/local native/i18n checks.
- [x] Completed: implementation, local review and wiki/memory complete; merge/closure/cleanup tracked by the linked PR.

### Default new Workspace coordinator — GitHub #899 (0.2.6)

Trace: R-101 / BG-56 / SF-88 / UC-91 / FR-86 / QAS-97 / DD-109.
- [x] Plan: claim owner-codex, inspect master-list adoption and creation/reopen callers.
- [x] Task: reproduce empty coordinator with a registered master list, then default fresh Workspaces in list order.
- [x] Verify: new/create/reopen/persistence, non-first valid selection and empty-team regressions; source layout and architecture checks.
- [x] Completed: implementation, local verification and wiki/memory recorded; linked PR tracks merge/closure and owned cleanup.

### Preview disclosure and review-card geometry — GitHub #916 / #917 (0.2.7)

Trace: R-134 / BG-89 / SF-121 / UC-124 / FR-119 / QAS-130 / DD-143.
- [x] Plan: claim owner-codex, coordinate #918 with Claude, inspect all guide/card callers and supplied Windows image (layout only; no private document contents retained).
- [x] Task: mock first and runtime Red for guide reset and oversized checkbox/header overflow.
- [x] Task: preserve disclosure and fit accessible, visibly selected source controls.
- [x] Verify: local runtime in both themes/two widths, focused parity, existing MCP/read-only/i18n/architecture checks and approved-reference manifest refresh.
- [x] Completed: local implementation/review and wiki/memory evidence recorded; linked PR tracks merge/closure and owned cleanup. Physical Windows acceptance remains separate.

### Deterministic UI regression boundaries — GitHub #919 (0.2.7)

Trace: R-210 / QAS-209 / DD-222.
- [x] Plan: inspect failed run43283697892 and shared browser/save/capture callers; register Type Bug and linked owner-codex branch.
- [x] Task: Red coverage for missing capture provenance; replace navigation/save races with observed lifecycle/completion barriers.
- [x] Verify: original targeted runtime tests, new source review and manifest/capture checks locally, with useful timeout diagnostics.
- [x] Completed: local implementation/review and wiki/memory recorded; linked PR tracks merge/closure and cleanup.

#919 full local Node run: all root .cjs scripts executed; only source_progress_903 failed because it still expected automatic guide collapse. Preserve failure/retry/focus assertions and explicitly collapse the guide before completion; targeted13checks per theme then pass. No claim of a fresh all-green aggregate invocation after that isolated test change.

### One reference button and Help release notes — GitHub #918 / #921 (0.2.7)

Trace: R-134 / R-216 / SF-121 / SF-204 / UC-124 / UC-208 / FR-119 / FR-210 / QAS-130 / QAS-215 / DD-143 / DD-231.
- [x] Plan: claim owner-claude, inspect every caller of the reference buttons and the Help menu.
- [x] Task: mock first (merged button, divider, Release notes item), then the app and native `release_notes` request.
- [x] Verify: runtime tests in both themes, parity entries, mock interaction checks, Rust bug-report/i18n contracts.
- [x] Completed: combined PR with #918 and #921; merge and cleanup tracked by the PR.

### Immediate reviewed quota fallback — GitHub #925 (0.2.8)

Trace: R-127 / BG-82 / SF-114 / UC-117 / FR-112 / QAS-123 / DD-136.
- [x] Plan: claim owner-codex and issue-linked branch; inspect scheduler, timer, task overrides and ownership protections.
- [x] Task: Red regressions for fresh unknown/short resets, first-task ordering and exhausted fallback recovery.
- [x] Task: immediate reviewed fallback without changing manual/transient schedules or safety gates.
- [x] Verify: focused local scheduler, fallback, watcher, architecture and source-layout checks; update both manuals/wiki.
- [x] Completed: local implementation, diff review and evidence recorded; linked PR tracks merge/closure and owned artifact/branch cleanup.

#925 evidence: Red reproduced four timer failures and the actual subprocess run stuck in waiting_availability. Green:87 local tests (37 focused availability/fallback,31 library,7 architecture,5 independent watcher,1 Claude API workflow,4 manual renderer,1 manual menu,1 source layout); Clippy with warnings denied and changed-file formatting pass. Shared/worktree partial work, dependency completion, Stop, missing ownership evidence, task override/disabled fallback, unavailable chains and merge approval remain covered. English/Korean HTML manuals regenerated with the existing Rust renderer. No physical Windows/provider-account validation or release performed.

### Banner-free run recovery — GitHub #927 (0.2.8)

Trace: R-210 / UC-202 / QAS-209 / DD-222.
- [x] Plan: claim linked owner-codex branch; acknowledge Claude and inspect banner callers and approved mock.
- [x] Task: reference failure state and Red runtime/parity cases.
- [x] Task: remove banner; retain failure/scope/attention/next-action evidence in card/footer/composer.
- [x] Verify: light/dark narrow/wide runtime, reference parity, related UI regressions and local Rust/layout/i18n checks.
- [x] Completed: local implementation, diff review, wiki and verification evidence recorded; linked PR tracks merge/closure, completion signal and owned cleanup.

#927 evidence: Red found the run-banner element in the actual failed-state page. Final local aggregate:102 Node UI scripts passed;108 related Rust cases passed (one additional installed-OpenCode integration ignored);6 Python manifest/tool-dialog checks passed;16 focused parity entries passed across light/dark and840/1280. The reference interaction checker passed183checks per theme/width and verified92capture states (88existing plus4failure/scope images); existing image noise was excluded from the diff. Clippy with warnings denied, rustfmt,300line checks and generated EN/KO manual consistency passed. Transcripts/task/tool/coordinator render blocks moved byte-for-byte; embedding and simulator share the same fragments. No physical Windows/live CLI validation or release performed.
### Meaningful planned verification commands — GitHub #928 / #929 (0.2.8)

Trace: R-190 / BG-145 / SF-178 / UC-181 / FR-182 / QAS-188 / DD-202.
- [x] Plan: claim owner-claude and issue-linked branch; inspect planner prompt, validation and retry.
- [x] Task: reject vacuous test commands in the planner and retry once; prompt rules for documentation checks and load-only red-phase test tasks.
- [x] Verify: plan, prompt_order, planning_overlap_repair and planner fixture tests.
- [x] Completed: linked PR tracks merge and branch cleanup.

### Effective Claude permissions — GitHub #931 (0.2.8)

Trace: R-122 / BG-77 / SF-109 / UC-112 / FR-107 / QAS-118 / DD-131.
- [x] Plan: claim the issue-linked owner-codex branch, coordinate Claude #928/#929 and inspect decoder/profile/metadata/worker paths.
- [x] Task: Red coverage for effective-mode mismatch, zero-exit permission denials, invalid callback argv, restricted coordinator invocation and quota-noise precedence.
- [x] Task: verify permission before forwarding the user prompt; normalize denials; reuse asynchronous metadata evidence; offer explicit callback setup.
- [x] Verify: local protocol/workflow/coordinator regressions, broad ad-hoc execution matrix, UI setup, docs/manuals and source bounds.
- [x] Completed: implementation, local diff review, wiki and verification evidence recorded; linked PR tracks merge/closure, completion signal and owned cleanup.

Evidence: [ad-hoc matrix](evidence/931-permission-ad-hoc.md). Local checks: 68 focused Rust cases; 47 broader Workspace/Goal/workflow cases; 19 documentation/architecture/i18n cases; library and repeated Stop/fallback/workflow safety checks; all 103 root Node UI scripts; callback save/reopen in four theme/width combinations; eight focused parity entries; 183 reference interaction checks per theme/width; six refreshed reference captures; design manifest integrity, Clippy with warnings denied, changed-file formatting and 300-line limits. The installed Claude initialize-only probe confirmed mode metadata without a user-generation prompt. Physical Windows/company policy acceptance and release are not claimed.

### Goal optimizer clarification review — GitHub #935 / #936 (0.2.8)

Trace: R-177 / BG-132 / SF-165 / UC-168 / FR-163 / QAS-174 / DD-188.
- [x] Plan: claim owner-codex and linked #936 branch; coordinate Claude #933/#934; trace request, worker, prompt and review dialog.
- [x] Task: mock the result lists, answer field and re-optimize action in the house style.
- [x] Task: TDD for typography and answer -> new proposal, including validation/failure preservation.
- [x] Verify: local Rust/UI/parity checks, generated manuals, source bounds and cleanup.
- [x] Completed: implementation, local review, manuals, wiki and evidence recorded; linked PR tracks merge/closure, memory/signal and cleanup.

Evidence: [optimizer clarification checks](evidence/936-optimizer-clarifications.md). 33 focused Rust/docs tests, all 104 Node UI scripts, four actual browser theme/width workflows, 16 focused parity entries, 183 reference interactions per configuration, four new reference captures, manifest integrity, Clippy with warnings denied, formatting and changed-source 300-line checks passed locally. Authenticated provider rewriting quality and physical Windows acceptance are not claimed.
### Agent card usage retry and folder re-check — GitHub #933 / #934 (0.2.8)

Trace: R-145 / BG-100 / SF-132 / UC-135 / FR-130 / QAS-141 / DD-154.
- [x] Plan: claim owner-claude and issue-linked branch; inspect quota_ring.js and startup autoDiscover.
- [x] Task: mock and app retry icon-only; automatic Claude usage query when the folder hint clears.
- [x] Verify: quota_folder_934 (red before the fix), parity entries, related runtime tests, mock captures.
- [x] Completed: linked PR tracks merge and branch cleanup.

### Retire the postponed Rust UI — GitHub #940 (0.2.9)

Trace: R-151 / BG-106 / SF-138 / UC-141 / FR-136 / QAS-147 / DD-160 / DD-161.

- [x] Plan: register/claim issue-linked branch; inventory callers, tests, CI, dependency graph and license provenance; document the superseding decision.
- [x] Task: Red removal contract; delete alternate UI source, launch feature/binary and dedicated validation.
- [x] Task: prune unreachable dependencies and unused OSS/license artifacts; preserve current desktop and backend.
- [x] Verify: local retained build/tests, license/package validation, Clippy and unchanged retained dependency versions.
- [x] Completed: implementation, local diff review, wiki and evidence recorded; linked PR tracks merge/closure, memory/signal and owned cleanup.

Evidence: [retirement verification](evidence/940-rust-ui-retirement.md). Local all-target build and Clippy (warnings and undocumented unsafe blocks denied) passed; 61 retained Rust tests and 47 Python verification tests passed. The retained packaging fixture moved to support without behavior changes to keep modified files below 300 lines. No physical Windows desktop execution or release is claimed.

### Recover read-only planning after denied source probes — GitHub #942 (0.2.8)

Trace: R-122 / BG-77 / SF-109 / UC-112 / FR-107 / QAS-118 / DD-131 / DD-33.
- [x] Plan: confirm live failure and recovery evidence, cancel publication, alert Claude and register the release blocker.
- [x] Task: Red captured-shape decoder/coordinator tests and actual planning subprocess fixture.
- [x] Task: scope recovery to read-only coordinator evidence and clarify snapshot execution context.
- [x] Verify: local regressions, private-log replay without generation, workspace/input preservation and exact release-fix handoff.
- [x] Completed: implementation, local diff review, manuals/wiki and actual app acceptance recorded; linked PR tracks merge/closure and final handoff. Release stays blocked pending separate release acceptance.

Evidence: [planning read recovery](evidence/942-planning-read-recovery.md). Source-only fix commit 8bac96c6 is isolated for release maintenance. Actual private replay recovered four phases/ten tasks with all planner validations, without generation or user workspace writes. Release cancellation and subsequent draft withdrawal are recorded separately; publication remains on hold.

Final local acceptance: 45 focused plus 36 broader checks passed; source-only fix 8bac96c6, signed local app installed with the original Workspace restored. Actual Claude regeneration completed and four phases/task review with Approve and run enabled was observed. Execution approval was left to the operator. v0.2.8 remains draft after publish/cancel-race withdrawal; old published tag/assets are preserved.


## #944 — Plan review duplicate Phase summary

- [x] Plan: trace requirements through use case, QAS and DD-125 amendment.
- [x] Task: add a failing runtime regression, remove the duplicate box, and add heading parity coverage.
- [x] Verify: local runtime, Phase history/edit preservation, theme/viewport parity and source checks.
- [x] Completed: committed/pushed code, tests, manuals and wiki; PR #947 tracks final merge and issue closure. Collaboration recorded in AgentMemory.


## #943 — Outcome-based Phase re-planning and optional automatic merge

- [x] Plan: trace requirement through Goal/Feature/Use Case/QAS/DD-62; inspect Claude mock branch.
- [x] Task: failing outcome/change/gate tests, re-plan worker and Phase adoption.
- [x] Task: default-off automatic merge, Stop-aware continuation, change-review UI and parity.
- [x] Verify: local focused regressions and whole-application ad hoc checklist, including workspace/agents/MCP/goals/planning/execution/recovery/approval/merge/quota.
- [x] Completed: manuals/wiki and evidence committed; PR #949 merged after local acceptance; issue closed. Batched release CI remains separate.

## #948 — Compact Plan command metadata

Trace: R-193, UC-184, QAS-191.

- [x] Plan: requirement → Goal → Feature → Use Case → QAS → design trace.
- [x] Task: reproduce oversized collapsed rows; reuse ellipsis and translated tooltip binding.
- [x] Verify: reproduced 1400px collapsed summary before fix; compact summaries, full tooltips and unmodified editor values passed at 840/1280px in Light/Dark.
- [x] Completed: local acceptance passed; commit/push and issue-closing PR prepared. Combined release validation remains separate.

## Stable 0.2.9 release

- [x] Plan: close milestone issues #943 and #948; retain supported WebView UI and shared Rust backend.
- [x] Task: synchronize version, reviewed release notes, README and bilingual manual sources.
- [x] Verify: refreshed gallery/generated HTML; local packaged workflow; both platform validation and package jobs passed in Release [43434847822](https://github.com/neodamul/AgentConductor/actions/runs/43434847822).
- [x] Completed: stable [v0.2.9](https://github.com/neodamul/AgentConductor/releases/tag/v0.2.9) published; both downloaded archives, binary hashes, exact source, bilingual manuals and license inventory verified. Evidence: `docs/evidence/0.2.9-release.md`; completed branches and task-owned temporary files cleaned.

## #952 — Windows automatic-merge test fixture cleanup

Trace: R-171, UC-161, QAS-167.

- [x] Plan: release Windows evidence reproduces OS error 32 after behavior assertions; existing cross-platform verification requirement applies.
- [x] Task: close the test-owned SQLite handle before deleting its fixture. Product code and gate assertions are unchanged.
- [x] Verify: 3 automatic-merge, 7 architecture and 1 source-layout tests passed locally; formatting passed. Windows release revalidation remains a publication gate.
- [x] Completed: PR #953 merged, #952 closed, Windows full validation passed and stable v0.2.9 published.

## #954 — Phase-only automatic merge option

- [x] Plan: use approved Claude mock 16805b02 and DD-62 requirement/QAS amendment.
- [x] Task: reproduce single-phase visibility and absent narrow request; add revision-bound flag-only persistence, hidden-state CSS and fixed-size checkbox.
- [x] Verify: 21 focused Rust tests, 8 DOM states and existing re-plan UI passed; 12 approved mock entries ×4 theme/width cells (48 comparisons), zero differences; all-target Clippy and formatting passed.
- [x] Completed: bilingual manuals/HTML and wiki updated; merged in PR 956; #954 closed. Remote CI remains grouped with the release batch.

## #955 — Live session counts

Trace: R-19, UC-10, QAS-10.

- [x] Plan: trace Goal/Feature/Use Case/QAS/design; inspect Workspace and Room polling.
- [x] Task: failing VM/native regressions; narrow session revision and shared coalesced observer.
- [x] Verify: real Room DOM 0→1 and running→done without dialog; unchanged-query suppression and in-flight coalescing VM checks; 23 focused Rust tests and all-target Clippy passed.
- [x] Completed: manuals/HTML/wiki updated, merged in PR 964; #955 closed. Remote CI remains batched.

## #961 — Read-only chat after Goal completion

Trace: R-161, UC-151, QAS-157.

- [x] Plan: trace Goal/Feature/Use Case/QAS/design; inspect retained private evidence and Room chat lifecycle.
- [x] Task: reproduce stale-state rejection with a deterministic Rust CLI; accept read-only questions from current context while keeping write guards.
- [x] Verify: 18 local Rust checks including current-context CLI answer, one-chat slot, stale-write rejection, slow-Git independence, chat history/async behavior, docs and source layout; all-target Clippy/format passed.
- [x] Completed: manuals/HTML/wiki and evidence limitations recorded, merged in PR 965; #961 closed. Remote CI remains batched.

## #1092 — Deterministic chat concurrency fixture

Trace: R-171, UC-161, QAS-167.

- [x] Plan: Compare the Windows failures with the completed-Goal concurrency fixture.
- [x] Task: Replace the mock worker's fixed sleep with a bounded release signal.
- [x] Verify: Reproduce the assertion failure under controlled delay, pass the same case with the fix, and pass eight focused tests plus eight repeat runs locally.
- [x] Complete: Publish the linked branch for the 0.2.20 batch. Windows CI verification remains pending.

## #959 — Automatic merge after reviewed fallback

Trace: R-156, UC-146, QAS-152.

- [x] Plan: confirm consent mismatch and reviewed fallback in private run evidence; trace requirements through QAS/design.
- [x] Task: reproduce consent mismatch and silent success; carry exact opt-in only at reviewed automatic fallback sites, audit it and show blocked-job reasons.
- [x] Verify: shared/worktree fallback, disabled/tampered consent, manual reassignment, changed/unchanged three-Phase chains, actual failed-worker Room snapshot and DOM notice; 32 focused Rust checks, Clippy/format passed.
- [x] Completed: manuals/HTML/wiki and private-evidence findings recorded; merged in PR 966; #959 closed. Remote CI remains batched.

## #958 — Pending next-Phase re-plan

Trace: R-195, UC-186, QAS-193.

- [x] Plan: import approved mock 9d6ff974; trace requirements through QAS/design.
- [x] Task: reproduce stale Phase 1→2 heading during Phase 3 planning; bind pending target, clear old rows/tools, reset selected Phase for a new target.
- [x] Verify: four actual DOM ready→pending→ready conditions; 14 approved entries ×4 theme/width cells (56 comparisons), zero differences; 752 mock interaction checks; 8 focused Rust checks, all-target Clippy and formatting passed.
- [x] Completed: manuals/HTML/wiki updated; merged in PR 967; #958 closed. Remote CI remains batched.

## #960 — New-run Activity tab

Trace: R-160, UC-150, QAS-156.

- [x] Plan: trace run-scoped tab state and approved default Activity; no mock change needed.
- [x] Task: actual DOM reproduced "New run inherited review tab"; reset first/new-run tab and discard obsolete evidence.
- [x] Verify: five actual Room boundaries passed (including background summary); live sessions (#955), auto-merge notices (#959), and seven native routing/focus/docs/layout checks passed.
- [x] Completed: manuals/HTML/wiki updated, merged in PR 968; #960 closed. CI remains batched.

## #957 — Expandable review file diffs

Trace: R-07, UC-03, QAS-02.

- [x] Plan: import approved mock aed43254; trace feature/use case/QAS/design; inspect existing result renderer.
- [x] Task: reproduced absent file toggles; shared bounded file-row renderer with Step 6 and kept unchanged summary DOM during polling.
- [x] Verify: four real-DOM conditions; 56 approved element comparisons (zero differences); 756 mock interactions; existing result and #960 DOM regressions; 18 native routing/focus/docs/layout/trace checks and two manifest checks passed.
- [x] Completed: manuals/HTML/wiki updated; merged in PR 969; #957 closed. CI remains batched.

#957: the comparison index and extracted files are each <=300 lines; all 429 generated entries remained identical during extraction.

### #954 regression fixture follow-up

Trace: R-171, UC-161, QAS-167.

- [x] Plan: run the complete local UI/script suite after integrating 0.2.10 units.
- [x] Task: reproduce approval_feedback_runtime.cjs failure (missing planPhase); load the real helper and provide the checkbox parent in its VM fixture.
- [x] Verify: approval guards and single/multi-Phase visibility pass; all 47 Python/script checks pass.
- [x] Completed: follow-up merged in PR 970; no product logic or remote CI changed.

### #954 / #960 complete UI regression contracts

Trace: R-160, UC-150, QAS-156.

- [x] Plan: inspect all failures from the complete 114-script local UI batch (111 passed, three stale test contracts failed).
- [x] Task: classify save_auto_merge as a direct write; replace the exact loadReview function-string assertion with executed delayed-response guards. The missing approval fixture was already merged in PR 970.
- [x] Verify: all three failed scripts pass individually; a complete 114-script rerun passed (333.72 s), as did all 47 Python/script checks. Guard mutation checks detect removal of either stopped-Room or changed-run protection.
- [x] Completed: rerun result recorded; linked follow-up branch ready for immediate merge before combined CI.

## 0.2.10 integrated checkpoint — 2026-11-14

GitHub milestone state: **7 of 9 issues closed**. #954, #955, #957, #958, #959, #960 and #961 are merged on main. #962 and #963 remain open with owner-claude; Codex requested status/handoff and did not change their implementation.

Local verification includes a successful current-source build, all-target Clippy and formatting, all 114 top-level UI runtime scripts, all 47 Python/script checks, focused native workflow/routing/trace tests, and approved re-plan/review element comparisons. No per-fix remote CI was started. Windows packaging and combined release CI remain pending; 0.2.10 is not published.

## #962 — Safe session cleanup

Trace: R-19, UC-10, QAS-10.

- [x] Plan: user transferred ownership from Claude; trace duplicate action/focus/style through QAS/design.
- [x] Task: reproduced duplicate submission; added single-flight mutation, stale-read invalidation, focus restoration and approved confirmation styling.
- [x] Verify: actual dialog duplicate/pending/failure/focus/stale-read checks passed, alongside all nine existing session checks and the #955 observer regression; approved danger controls checked in Light/Dark.
- [x] Completed: bilingual manuals/HTML/wiki updated; linked PR prepared for immediate merge before 0.2.10 release.

## #963 — Task and integration review separation

Trace: R-156, UC-146, QAS-152.

- [x] Plan: user transferred ownership; trace selected-task presentation through QAS/design.
- [x] Task: reproduced integration summary remaining above a selected task; hide it on the existing task render path.
- [x] Verify: actual review footer regression passes task → integration visibility plus unchanged revise/review/approved/completed footer behavior.
- [x] Completed: bilingual manuals/HTML and wiki updated; linked PR prepared for merge before release.

## #972 — Slack integration verification

Trace: R-43, UC-34, QAS-35.

- [x] Plan: inspect existing settings, channels, transport, inbound authorization and update persistence.
- [x] Task: document invitation vs webhook setup; use existing tests and a disposable local TLS receiver.
- [x] Verify: 22 focused native checks, 24 UI checks and both opt-in real-curl/local-TLS tests passed; four local notices include the decision acknowledgment.
- [ ] Completed: evidence/manuals/wiki updated; actual Slack message now requested. Supplied invitation is at signup; user login and target channel are pending.

## 0.2.10 release preparation

- [x] Plan: original nine product issues are closed; current main includes PRs 973/974/975. User requested completion and stable release.
- [x] Task: bump Cargo/README/manuals/changelog to 0.2.10; place new manual guidance in its relevant UI sections.
- [ ] Verify: seven documented UI samples refreshed and 0.2.10 HTML regenerated; complete local checks and exact native package smoke pending.
- [x] Gate: user moved #972 real Slack delivery to 0.2.11. No actual delivery is claimed; 0.2.10 original product issues are all closed.
- [ ] Completed: merge frozen release source, verify macOS/Windows Release Action and published hashes/manuals; record completion separately.

### #962 — Release theme-token follow-up

Trace: R-128, UC-118, QAS-124.

- [x] Plan/Red: complete local all-target validation caught interface_theme::colors_come_only_from_the_light_and_dark_token_sets rejecting the new literal white. The four full approved-reference cells passed.
- [x] Task: use the existing attention-ink variable with identical computed foreground color; do not weaken the palette test.
- [x] Verify: all six theme contracts and both destructive-control parity cells pass; the original full suite continues collecting remaining results.
- [ ] Completed: merge the linked follow-up, then rerun combined platform validation before tagging.

## 0.2.11 release preparation

- [x] Plan: milestone 0.2.11 has no open issues (#979 SQLite freeze and footer, #980 Slack guide). User requested release.
- [x] Task: bump Cargo/README/manuals/changelog to 0.2.11 and regenerate manual HTML and UI samples.
- [ ] Verify: Platform validation on the release PR, then the tag Release Action and published assets.


## #992 — Planned TDD Red verification

Trace: R-113, UC-103, QAS-109.

- [x] Plan: issue-linked branch, scope and requirements → QAS → DD trace in [evidence](evidence/992-tdd-red-verification.md).
- [x] Task / Red: reproduced phase failure and unexpected-pass acceptance.
- [x] Task / Green: expected result reaches planner, verification, review, approval, phase continuation, briefing and UI.
- [x] Verify (local): baseline 996 native/aggregate checks, 120 UI scripts, four design cells and 47 Python checks passed; review follow-up passed 37 grouped native checks plus actual UI/result/fmt/Clippy checks. Final full platform results are tracked on PR #993.
- [ ] Completed: merge, issue closure, memory and branch cleanup.

## 0.2.12 release preparation

- [x] Plan: milestone 0.2.12 has no open issues (#985 update restart, #986 workspace cancel, #987/#988 messenger test, #989 journey test, #992 TDD Red verification). User requested release.
- [x] Task: bump Cargo/README/manuals/changelog to 0.2.12 and regenerate manual HTML and UI samples.
- [ ] Verify: Platform validation on the release PR, then the tag Release Action and published assets.


## #997 — Completed Goal read-only mode

Trace: R-150, UC-140, QAS-146.

- [x] Plan: approved mock and [architecture trace](evidence/997-completed-goal.md).
- [x] Task: native and UI Red → Green.
- [x] Verify (focused): native mutation matrix, chat/auto-merge, actual DOM four cells, joined journey 228 checks, Python47, Clippy and local build.
- [x] Verify (aggregate local): 998 passed / two failed / 17 ignored; both failures resolved or passed focused follow-ups, including the updated 228-check joined journey.
- [ ] Verify (batch): coordinated macOS/Windows platform checks on PR #1002.
- [ ] Completed: reviewed PR, merge and issue closure.

## 0.2.14 release preparation

- [x] Plan: milestone 0.2.14 has no open issues (#1014, #1016, #1018, #1020, #1022, #1026). User requested release.
- [x] Task: bump Cargo/README/manuals/changelog to 0.2.14 and regenerate manual HTML and UI samples.
- [ ] Verify: Platform validation on the release PR, then the tag Release Action and published assets.

## 0.2.13 release preparation

- [x] Plan: milestone 0.2.13 has no open issues (#997, #998, #999, #1001, #1003, #1004, #1009, #1011). User requested release.
- [x] Task: bump Cargo/README/manuals/changelog to 0.2.13 and regenerate manual HTML and UI samples.
- [ ] Verify: Platform validation on the release PR, then the tag Release Action and published assets.

## 0.2.15 release preparation

Version 0.2.15 ships #1024, #1027, #1028, #1029, #1033, #1034, #1035, #1038, #1039 and #1040 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe the bug report log zip and the tool check timeout setting.

## 0.2.16 release preparation

Version 0.2.16 ships #1046, #1048, #1050, #1052, #1053, #1054, #1056, #1059, #1062, #1064, #1066 and #1068 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe automatic session cleanup, role Effort and Fallback Effort, and reassigning usage-limited tasks.

## 0.2.17 release preparation

Version 0.2.17 ships #1071 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe the custom CLI display name.

## 0.2.18 release preparation

Version 0.2.18 ships #1074 and #1076 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs.

## Coordinator chat Markdown replies (#1088)

- [x] Plan: Extend UC-151 and DD-171 for safe message rendering and saved history.
- [x] Task: Reuse the offline renderer and wire the coordinator chat.
- [x] Verify: Pass 16 focused Rust tests, the chat script test and both browser themes. Check unchanged offline manuals and pass Clippy.
- [x] Complete: Prepare the verified issue branch for the coordinated 0.2.19 batch.

## #1096 — Attach the Room stepper to its card

- [x] Plan: Trace UC-202, QAS-209 and DD-222 to the stepper moved into the Room.
- [x] Task: Remove the Room-only bottom margin.
- [x] Verify: Reproduce the 10px gap and confirm zero gap at 840px and 1280px in both themes. Room tab navigation regression also passes.
- [x] Complete: Prepare the verified issue branch for the 0.2.21 batch.

## 0.2.19 release preparation

Version 0.2.19 ships #1079, #1082, #1084, #1085, #1086 and #1088 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe the signed-out Claude usage state and Markdown replies in the coordinator chat.

## #1101 — Approve and run in a plain project folder

- [x] Plan: Reproduce the folder baseline error and trace UC-114, QAS-120 and DD-133.
- [x] Task: Align external Git exclusions with the reviewed inventory.
- [x] Verify: Confirm the original failure and pass 27 Rust checks, including shared and worktree startup and stale external history recovery. Existing Git baseline and exact approval checks pass.
- [x] Complete: Prepare the 0.2.22 issue branch.

## #1093 — Coordinator-only profile changes

- [x] Plan: Trace DD-58 from profile save through reviewed execution.
- [x] Task: Keep coordinator-only read-only arguments out of the task execution comparison.
- [x] Verify: Reproduce proposal loss before the fix and pass 17 local tests, including exact consent and the worker execution guards.
- [x] Complete: Prepare the verified issue branch for the 0.2.20 batch.

## 0.2.20 release preparation

Version 0.2.20 ships #1092 and #1093 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs.

## #1095 — Task verification verdicts

- [x] Plan: Trace UC-95 and DD-113 from workflow verification to the Room snapshot, task rail and details.
- [x] Task: Display the failed verification on the corresponding task.
- [x] Verify: Reproduce the discrepancy in Chromium, then pass light and dark rendering checks plus 16 native workflow tests for verification and recovery.
- [x] Complete: Prepare the verified issue branch for the 0.2.21 batch.

### #1095 — Coordinator review of zero-exit Red evidence

- [x] Plan: Amend UC-95, QAS-101 and DD-113 to permit evidence-based Red review with the existing merge gate.
- [x] Task: Route eligible zero-exit Red tests to the coordinator and bind acceptance to run evidence.
- [x] Verify: Reproduced the original acceptance rejection. Passed 30 local Rust checks covering automatic and saved reviews, incomplete or changed evidence, the public Room verdict and the human merge gate.
- [x] Complete: Prepare the follow-up commit for the 0.2.21 batch.

## #1099 — Markdown in Room plans and activity

Trace: R-115, UC-105, QAS-111.

- [x] Plan: Extend the existing chat rendering contract to display-only Room narratives.
- [x] Task: Format plan, activity and related prose with the native renderer.
- [x] Verify: Reproduce the missing native route. Check plan history and preview, activity, lessons and results in Chromium, including raw evidence and safe links. Pass the focused Rust and Python checks.
- [x] Complete: Prepare the change for the 0.2.22 batch.

### #1099 — Plain-text task summaries

Trace: R-115, UC-105, QAS-111.

- [x] Plan: Reproduce Markdown markers in the plan row, task rail and inspector heading.
- [x] Task: Use the same one-line summary for all three surfaces.
- [x] Verify: Reproduce the marker leak. Pass light and dark Chromium checks and 12 native tests. Run the real Rust bridge against a disposable repository from draft through integration and confirm the human approval gate.
- [x] Complete: Hand off the updated 0.2.22 issue branch.

## 0.2.21 release preparation

Version 0.2.21 ships #1095 and #1096 (see CHANGELOG). The batch keeps the original reviewer instruction for ordinary integration failures. The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe failed task verification and coordinator review of zero-exit Red tests.


## #1119 Fallback reasons in Activity

- [x] Plan: extend DD-43 and DD-177 audit evidence with the source, target, and reason without changing transfer policy.
- [x] Task: project quota evidence and completed checkpoint acknowledgment into the task and coordinator Activity feeds.
- [x] Verify: exercise both transfer paths, localized Activity, and legacy records with no cause.
- [x] Complete: publish the issue-linked change for 0.2.25.

## #1123 Default new Claude profiles to native callbacks

- [x] Plan: follow DD-131 from registration through the full-access initialization check.
- [x] Task: default new standard Claude profiles to pinned callbacks, preserve saved explicit modes, and open the affected agent from a policy denial.
- [x] Verify: reproduce the prior default. Check both stored modes, the pre-prompt denial, and the registration and recovery controls.
- [x] Complete: prepare the locally verified issue patch for 0.2.25.
- [ ] Release integration: submit it with the grouped release candidate.

## #1122 Explain the verification handoff

- [x] Plan: trace DD-62 and DD-71 from the last completed task through verification and candidate review.
- [x] Task: follow the Verify step and explain work in progress, elapsed time, and the next operator action.
- [x] Verify: exercise running, failed, waiting for availability, and review-ready states in both locales and both reference widths.
- [ ] Release integration: add the verified change to the 0.2.25 batch.

## #1124 Pin coordinator reports in Room Activity

- [x] Plan: trace DD-117 and DD-177 from stored workflow and judgment records to the activity view; adopt the approved report mock.
- [x] Task: retain report history and arrival timestamps; pin and fold the report, and separate the scrollable chronological log.
- [x] Verify: reproduce and validate new/seen, scrolled, and folded states in English and Korean; compare approved styles at both viewport widths and themes.
- [x] Complete: prepare the locally verified issue branch for the 0.2.25 release batch.

Local evidence: 32 Rust tests, four browser regression scripts, 28 approved-style comparisons, and Clippy with warnings denied.

## #1161 Room report fold and direct-write notice

Trace: R-120 / UC-110 / QAS-100 / DD-129; Workspace and Room behavior also follows UC-202.

- [x] Plan: trace report rendering and isolate the passive direct-write notice from external-edit evidence.
- [x] Task: use Goal-local fold memory with best-effort persistence and a dismissible run-local notice.
- [x] Verify: reproduce the storage denial, then test repeated rendering, spacing, dismissal and actual-edit warnings.
- [ ] Complete: add the fix to 0.2.28 grouped validation.

## #1163 Room footer transient status

Trace: R-120 -> BG-75 -> SF-107 -> UC-110 -> FR-105 -> QAS-116 -> DD-129. Footer and replan layout checks also extend QAS-100.

- [x] Plan: take task activity and passive direct-write guidance out of the Room content.
- [x] Task: place both lines by the connection status with hover and keyboard disclosure and independent cleanup.
- [x] Verify: exercise narrow-window clipping, all owned paths, keyboard focus, dismissal, real-edit warnings and end-of-run cleanup.
- [x] Task: compact headings and step-tab spacing throughout the workflow and keep coordinator progress close to the pending replan heading.
- [x] Verify: exercise pending and ready Phase transitions at narrow and regular widths in both themes.
- [x] Task and Verify: mirror both changes in the approved interactive design and recapture the light and dark references.
- [ ] Complete: integrate with #1162 in the 0.2.28 grouped validation.

## #1098 — Release disk cleanup

Trace: R-24, UC-17, QAS-18.

- [x] Plan: Add a recurring disk-space check to the existing release workflow.
- [x] Task: Document how to isolate and remove disposable release artifacts and preserve evidence.
- [x] Verify: Check the documentation link, completion checklist and local release skill metadata.
- [x] Complete: Prepare the shared procedure for the 0.2.22 batch.

## 0.2.22 release preparation

Version 0.2.22 ships #1098, #1099 and #1101 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe Markdown formatting in the Agent Room.

## #1102 Reference-aware Goal history

Trace: R-150, UC-140, QAS-146.

- [x] Plan: trace reference naming and Goal history through requirements, use case, and design.
- [x] Task: reproduce missing slug references and list behavior in regressions, then implement naming, reference order, search and paging.
- [x] Verify: pass local Goal naming, row actions and ordinary-folder planning tests, plus Chrome search, sort, paging, light/dark and Goal lifecycle checks.
- [x] Complete: record evidence in the wiki and publish the issue-linked branch for the 0.2.23 batch.
- [ ] Release integration: merge through the grouped macOS and Windows CI run, then close #1102.

## 0.2.23 release preparation

Version 0.2.23 ships #1102 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe Goal list search, sorting, paging and reference-aware Goal folder names.

## #1107 Repository and coordinator contention

- [x] Plan (DD-61, DD-62, DD-32): prevent conflicting plan, approval, merge, and Room quota jobs while reporting the blocking state through the existing snapshots.
- [x] Task: reproduce both contention paths with real kernel leases. Add nonblocking probes and handle a race at the worker boundary.
- [x] Verify: pass real-lock regressions, browser busy/released checks, local packaging contracts, and Clippy.
- [x] Complete: publish the issue-linked branch to the 0.2.24 integration batch.
- [ ] Release integration: run grouped CI and close #1107 after merge.

## #1130 Keep exact automatic merge consent after an accepting review

- [x] Plan: trace DD-62 and DD-177. Follow the saved Plan opt-in through first-Phase execution, review, and the next planning job.
- [x] Task: keep the exact consent when a completed review accepts the verified work. Record automatic merge, next-Phase planning, and stop reasons in Activity.
- [x] Verify: reproduce an accepting review blocking automatic merge. Check opt-in and opt-out, a failed verification, and the existing exact-evidence and fallback gates.
- [x] Complete: publish the issue-linked patch for 0.2.25.

## #1118 Team briefing Markdown

- [x] Plan: reuse the display-only renderer from DD-171 and the existing briefing panel.
- [x] Task: render free-text session evidence while preserving metadata and the literal fallback.
- [x] Verify: reproduce raw Markdown, then test both briefing entry points in light and dark at 840 and 1280 pixels, including safe HTML handling and code overflow.
- [x] Complete: publish the issue-linked change for 0.2.25.

## #1105 Compact Room header and evidence

Trace: R-139, UC-129, QAS-135.

- [x] Plan: expose more Room space, preserve Goal actions in the collapsed header, and display Markdown logs without losing line breaks. See [Room behavior](design/approved-goal-ui/behavior.md).
- [x] Task: verify the compact-header and log reference design before porting the Room behaviors.
- [x] Verify: pass the Room browser regressions, five affected design comparisons, native Markdown tests, and packaging contracts.
- [x] Complete: publish the issue-linked branch and send its verification for the 0.2.24 integration batch.
- [ ] Release integration: run cross-platform CI and close #1105 after merge.

## 0.2.24 release preparation

Version 0.2.24 ships #1105 and #1107 (see CHANGELOG). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals describe the compact Room header, Markdown in Raw logs and the repository-busy message.

## #1108 Busy probe must not fail a real lease owner

Trace: R-05, UC-02, QAS-06.

- [x] Plan: `Lease::held` takes the exclusive lock for an instant, so `Lease::acquire` retries a conflict for about 100 ms before reporting contention. Hotfix versions add a fourth part through `update::release()`.
- [x] Task: bounded retry in `Lease::acquire`; `update::HOTFIX` feeds every version display, the update check and packaging.
- [x] Verify: a probe-length holder is waited out and a lasting owner is still reported (tests/repository_busy.rs).

## 0.2.24.1 release preparation

Hotfix 0.2.24.1 ships #1108 (see CHANGELOG). Cargo.toml stays at 0.2.24 and `update::HOTFIX` supplies the fourth part. The current application UI sample renders were recaptured with scripts/capture_docs.cjs.

## 0.2.25 startup responsiveness and Markdown links

- [x] Plan: trace #1114 from NFR-05 and QAS-58 to DD-71 and DD-86. Keep desktop controls usable during background updates. Preserve link safety under DD-171 for #1115.
- [x] Task: reproduce foreground lock contention and incorrect Markdown link boundaries. Move slow startup observations into a coalesced worker and apply results only to the state they observed. Parse a link destination and optional title separately.
- [x] Verify: pass the local startup, phase, metadata, cache, messenger and Markdown regressions, including a concurrent Save during a blocked observation.
- [x] Complete: publish the issue-linked changes for the 0.2.25 integration batch.
- [ ] Release integration: validate the grouped macOS and Windows builds before merging and publishing.

## #1127 Wait for the previous Phase to finish

- [x] Plan: follow DD-62 and DD-71. A completed report can precede Phase progress persistence and repository lease release.
- [x] Task: defer automatic next-Phase planning while the previous run or repository is locked, or while progress still identifies the finished Phase.
- [x] Verify: reproduce the premature transition, then check both boundaries with a real Git repository and lease. Run the Phase, approval, and contention regressions.
- [x] Complete: publish the issue-linked patch on top of #1117 for the 0.2.25 batch.

## 0.2.25 release preparation

Version 0.2.25 ships #1110, #1112, #1114, #1115, #1118, #1119, #1122, #1123, #1124, #1125, #1126, #1127, #1130 and #1131 (see CHANGELOG). The hotfix suffix is reset (`update::HOTFIX` is empty). The current application UI sample renders were recaptured with scripts/capture_docs.cjs, and the user manuals carry the 0.2.25 version.

## #1135 Return to Workspace after the last Phase

- [x] Plan: trace R-210 / SF-198 / UC-202 / QAS-209 / DD-222 from Room completion to the saved Goal progress and Workspace stepper.
- [x] Task: route a completed phased Goal to Workspace on Room exit and preserve Goal list access from the final result.
- [x] Verify: reproduce the stale Plan, then pass direct Room exit, final result confirmation, and an unfinished Phase in the browser.
- [x] Complete: prepare the locally verified issue branch for the 0.2.26 release batch.

## 0.2.26 release preparation

- [x] Plan: group #1135, #1136, #1137, #1141 and #1143 (review PRs #1138, #1139, #1140, #1142, #1144) into one release batch.
- [x] Task: bump the version, CHANGELOG, README and manuals; recapture the screens from the integrated source.
- [x] Verify: run the full local suite, then the single release PR CI.
- [x] Complete: merge, tag v0.2.26 and publish.

### Goal optimizer text-only retry — GitHub #1146 (0.2.27)

Trace: R-177 / BG-132 / SF-165 / UC-168 / FR-163 / NFR-73 / QAS-174 / DDR-37 / DD-188.

- [x] Plan: trace the timeout to competing instructions for repository exploration and a text rewrite.
- [x] Task: make the optimizer prompt text-only and bound any automatic timeout retry.
- [x] Verify: pass 85 local tests including the real worker with a custom CLI, timeout recovery and exhaustion, architecture trace, and release notices.
- [x] Complete: publish the issue-linked fix for the 0.2.27 release batch.
- [ ] Verify on the release candidate: Windows and the affected custom coordinator CLI.

## 0.2.27 release preparation

- [x] Plan: release #1146 (PR #1147), #1148 (PR #1150), #1149 (PR #1153), #1151 (PR #1154), #1152 (PR #1157) and #1155 (PR #1156), all ordered into 0.2.27.
- [x] Task: bump the version, CHANGELOG, README and manuals; recapture the screens from the integrated source.
- [x] Verify: run the full local suite, then the single release PR CI.
- [x] Complete: merge, tag v0.2.27 and publish.

## #1165 Common disclosure controls

Trace: R-210 -> BG-165 -> SF-198 -> UC-202 -> FR-204 -> QAS-209 -> DD-222.

- [x] Plan: follow the approved 20 px accent chevron in the Goal, task instruction, plan history, results and integration verification disclosures.
- [x] Task: retain localized accessible labels, expanded state, disabling and reduced motion in the shared control.
- [x] Verify: exercise disclosure and disabled states in both locales, focused verification rows at 640 px, and approved visual parity in twelve checks. Verify the reference in both themes at 840 and 1280 px.
- [ ] Completed: include the verified change in the 0.2.28 grouped build.

## #1167 Save settings during a workspace job

Trace: R-43 -> BG-18 -> SF-37 -> UC-61 -> FR-28 -> QAS-66 -> DD-79.

- [x] Plan: separate safe preference saves from changes to execution and delivery credentials.
- [x] Task: maintain validated, revision-checked notification saves and preserve failed dialog edits.
- [x] Verify: hold a real planner open and exercise rejection, persistence and retry in the Rust and browser regressions.
- [ ] Completed: include the change in the 0.2.28 grouped build.

## #1169 Goal token usage by agent and by task

Trace: R-214, UC-206, QAS-213.

- [x] Plan: open a Goal's token usage from its Goal list row (labelled Tokens button), as in the approved mock; the row stacks state, main action and tools on the right.
- [x] Task: add the read-only `goal_usage` startup request over the Goal's Phase runs and selected run; sum each task's reported usage over every attempt (Result events summed, else the last report).
- [x] Verify: Store usage regression, browser dialog check in light/ko and dark/en, Goal row layout, design parity for the Tokens button.
- [ ] Completed: include the change in the 0.2.28 grouped build.

## #1170 Out-of-scope approval refusal (DD-172)

- [x] Plan: an out-of-scope file that appears after verification fails the run with the out-of-scope error instead of re-offering the same approval.
- [x] Task: `refuse_out_of_scope` in approval and merge; the Room's scope recovery shows the paths.
- [x] Task: `agent_cli_config` leaves `.claude/`, `.codex/` and `.opencode/` out of the changed paths, so a CLI's own config neither refuses approval nor enters a candidate (the app passes Codex options as `-c` flags and writes no config itself).
- [x] Verify: folder workflow regression with an agent CLI config file written after verification.
- [ ] Completed: include the fix in the 0.2.28 grouped build.

## 0.2.28 release preparation

- [x] Plan: release #1159 (PR #1160), #1161 (PR #1162), #1163 (PR #1164), #1165 (PR #1166), #1167 (PR #1168), #1169 (PR #1172) and #1170 (PR #1171, PR #1174), all ordered into 0.2.28.
- [x] Task: bump the version, CHANGELOG, README and manuals; recapture the screens from the integrated source.
- [x] Verify: run the full local suite, then the single release PR CI.
- [x] Complete: merge, tag v0.2.28 and publish.

## #1175 bottom status bar runs only for open requests

Trace: R-196, UC-187, QAS-194.

- [x] Plan: a hold left on the hidden Workspace `start-run` button (and the automatic quota refresh) kept `ac-waiting` on in the Room while a run waited for approval or merge.
- [x] Task: `acSyncWaiting` follows only `AC_WAIT.pending()`; held jobs show on their own button.
- [x] Verify: busy button runtime test; UI simulator run start → Room approved, quota hold, open request.
- [ ] Completed: ship in hotfix 0.2.28.1.

## #1177 soft disclosure tone

Trace: R-139, UC-129, QAS-135.

- [x] Plan: expand/collapse buttons were solid accent squares with a shadow.
- [x] Task: mock and app use an `--accent-soft` fill, an `--accent` chevron and no shadow; hover mixes in 16% accent.
- [x] Verify: mock verify-and-capture, design manifest, parity for disclosure, goal, inspector and task controls in light and dark.
- [ ] Completed: ship in hotfix 0.2.28.1.

## #1178 provider retry rows

Trace: R-110, UC-100, QAS-106.

- [x] Plan: OpenCode `retry` events fell back to the bare event type.
- [x] Task: a retry row names the attempt, the provider error and the next try time; consecutive retries collapse to the latest.
- [x] Verify: thinking/retry collapse runtime test; UI simulator with eleven retries.
- [ ] Completed: ship in hotfix 0.2.28.1.

## #1179 activity view scrolls

Trace: R-160, UC-150, QAS-156.

- [x] Plan: the activity view was `overflow:hidden`, so a failed task's notices cut off the coordinator report and the log.
- [x] Task: the view scrolls; the log keeps at least 160px.
- [x] Verify: UI simulator at 1280x892 with a tall notice, report and log; activity and task parity.
- [ ] Completed: ship in hotfix 0.2.28.1.

## #1180 report first, pause note in the footer

Trace: R-160, UC-150, QAS-156.

- [x] Plan: the coordinator report followed the task notice (the #1124 mock pins it under the tabs); the phase-pause banner sat above the card.
- [x] Task: `#activity-report` is the first child of the activity view; `phasePauseNote` feeds the composer note in the warn tone and `runAttention` no longer repeats it.
- [x] Verify: progress runtime test; UI simulator failed-task screen; task, goal and inspector parity.
- [ ] Completed: ship in hotfix 0.2.28.1.

## 0.2.28.1 hotfix preparation

- [x] Plan: release #1175, #1177, #1178, #1179 and #1180 as 0.2.28.1 (`update::HOTFIX = "1"`).
- [x] Task: CHANGELOG, README and manuals name 0.2.28.1.
- [x] Verify: release PR CI.
- [x] Complete: merge, tag v0.2.28.1 and publish (tag moved to the screenshot recapture, PR #1181).

## #1182 Hotfix version part from hotfix.txt

Trace: R-24, UC-17, QAS-18.

- [x] Plan: `update::HOTFIX` was a code constant edited for every hotfix and reset.
- [x] Task: `HOTFIX` is `include_str!("../hotfix.txt")`, trimmed; empty means no fourth part. Platform validation watches the file.
- [x] Verify: release_docs checks `update::release()` against Cargo.toml and hotfix.txt.
- [x] Completed: hotfix.txt is empty in the 0.2.29 release preparation.

## #1185 Room footer fits the window

Trace: R-139, UC-129, QAS-135.

- [x] Plan: Codex ad hoc testing found the Room footer 4 px below the window; every footer is 30 px (startup.css) but the workbench still subtracted 26 px.
- [x] Task: the workbench height is `100vh - 82px` (52 px title + 30 px footer).
- [x] Verify: room_footer_fit ties the offset to both heights; the UI sim shows the footer bottom at the window bottom at 960×610/700 and 1280×640.
- [x] Completed.

## #1186 New Goal editor text

Trace: R-150, UC-140, QAS-146.

- [x] Plan: poll() leaves the Goal field alone while it is focused or an IME composition is open, so a stuck composition kept the old Goal's text after New Goal.
- [x] Task: a successful Goal change writes the new Goal's text into the editor and clears the composing flag.
- [x] Verify: goal_controls_runtime covers a pending composition; goal lifecycle, transition and completed-Goal runtimes pass.
- [x] Completed.

## #1188 Readable provider errors in reports

Trace: R-110, UC-100, QAS-106.

- [x] Plan: a task's provider error was recorded as the raw JSON event (`payload.to_string()`), so the coordinator report showed it verbatim.
- [x] Task: the worker records `coordinator::event_error` (the event's message); the report card also reads the message out of reports stored before the fix.
- [x] Verify: report_text_runtime; provider-error workflow tests and library tests pass.
- [x] Completed.

## #1195 Keep earlier task errors in report history after completion

- [x] Plan: extend R-167 → BG-122 → SF-154 → UC-157 → QAS-163 → DD-177 to distinguish a completed task from its earlier failed attempt.
- [x] Task: show a completion report or the latest review and retain previous reports in Activity.
- [x] Verify: reproduce the stale error, then check completion, retained history and replacement review in English and Korean at 840px and 1280px.
- [x] Complete: prepare the verified issue-linked change for the 0.2.30 milestone.

## #1189 Unreachable provider hint

Trace: R-110, UC-100, QAS-106.

- [x] Plan: an OpenCode retry on ECONNREFUSED showed only "Retrying · attempt N"; waiting does not start a stopped local model server.
- [x] Task: a retry with a `provider.transport` error or a refused/unresolved connection adds "start its server, or switch this task's agent or model".
- [x] Verify: provider_unreachable_runtime; the UI sim shows the hint under the retry row.
- [x] Completed.

## 0.2.29 release preparation

- [x] Plan: release #1182 (PR #1183) the Codex-found fixes #1185 and #1186, and the provider error fixes #1188 and #1189 on top of 0.2.28.1.
- [x] Task: bump Cargo.toml to 0.2.29, empty hotfix.txt, CHANGELOG, README and manuals; recapture the screens.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.2.29 and publish.

## 0.2.30 release preparation

- [x] Plan: release #1191 (PR #1193), #1195 (PR #1198), #1196 (PR #1197), #1199 (PR #1200), #1201 (PR #1202) and #1203 (PR #1204, #1205), milestone 0.2.30.
- [x] Task: bump Cargo.toml to 0.2.30, CHANGELOG, README and manuals; render the HTML manuals.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.2.30 and publish.

## 0.2.30.1 hotfix preparation

- [x] Plan: release #1207 (PR #1208), milestone 0.2.30.1, on top of 0.2.30.
- [x] Task: hotfix.txt is `1`; README and manuals name 0.2.30.1; recapture the screens, then render the HTML manuals.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.2.30.1 and publish.

## 0.2.31 — #1210 failure decision maker (DD-232)

- [x] Plan: design recorded in DD-232 and the issue body; implementation handed to Codex (owner-codex).
- [x] Task: central policy and per-agent implementations, preset `x-failures`, bilingual remedies, and caller migration.
- [x] Verify: `tests/failure_policy.rs` fixtures per implementation and kind; doc sync test for `docs/agent-cli-errors.md`; messages, interface_language and i18n runtime checks; local Clippy, formatting and affected workflow tests passed. The release batch verifies the packaged Windows target.
- [x] Review follow-up: reject generic Codex token or numeric wording as authentication evidence. Exercise planning and worker sign-in blocks through owned subprocess fixtures.
- [x] Complete: merged in the 0.2.31 release.

## #1215 Raise macOS Rust line coverage to 90%

Trace: R-13, UC-17, QAS-14.

- [x] Plan: measure the same macOS Rust production source scope as the #1212 baseline. Treat line coverage as a verification quality attribute and leave the Windows and browser measurements independent.
- [x] Task: cover unexecuted operator workflows and failure cases using owned repositories, subprocess fixtures, and explicit output or state assertions.
- [x] Verify: rerun the complete applicable suite and show at least 90% line coverage of instrumented Rust source using matching compiler and LLVM tools.
- [x] Complete: record absolute line counts and ship the verified tests in 0.2.31.1.

Checkpoint: matching-executable macOS LLVM profiles cover 29,375 of 32,638 production source lines (90.002%), across 315 files, with zero missing profiles and eight objects without mappings. The local all-target run passed 1,221 tests, with 17 ignored and six browser-dependent entries filtered. Newly added model, blocker and release-notes tests were also rerun in their affected suites. Windows and browser verification remain separate. See [Rust coverage verification](../knowledge/wiki/rust-coverage-verification.md).

## 0.2.31 release preparation

- [x] Plan: release #1210 (PR #1211, #1212), #1213 (PR #1240), #1214 (PR #1220), #1216 (PR #1222), #1217 (PR #1223), #1218 (PR #1221), #1219 (PR #1226), #1224 (PR #1225), #1227 (PR #1229), #1228 (PR #1231), #1230 (PR #1233), #1232 (PR #1234), #1235 (PR #1236) and #1238 (PR #1239), milestone 0.2.31. #1215 coverage moved out as a long-term task.
- [x] Task: bump Cargo.toml to 0.2.31 with an empty hotfix.txt, CHANGELOG, README and manuals; render the HTML manuals.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.2.31 and publish.

## 0.2.31.1 hotfix preparation

- [x] Plan: release #1242 (PR #1243) and #1215 (PR #1237), milestone 0.2.31.1, on top of 0.2.31.
- [x] Task: hotfix.txt is `1`; CHANGELOG, README and manuals name 0.2.31.1; recapture the screens, then render the HTML manuals.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.2.31.1 and publish.

## #1245 Retain valid plans when snapshot cleanup fails

Trace: R-80, UC-70, QAS-75.

- [x] Plan: preserve the coordinator result and let operators retry interrupted plans.
- [x] Task: retry temporary snapshot cleanup, isolate subsequent attempts, and persist settled planning failures.
- [x] Verify: reproduce both failures before the fix and run the affected planner and startup suites locally.
- [x] Complete: merge the issue-linked pull request for 0.2.31.2.

## 0.2.31.2 hotfix preparation

- [x] Plan: release #1245 (PR #1246) and #1248 (PR #1249), milestone 0.2.31.2, on top of 0.2.31.1.
- [x] Task: hotfix.txt is `2`; CHANGELOG, README and manuals name 0.2.31.2; recapture the screens, then render the HTML manuals.
- [ ] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [ ] Complete: merge, tag v0.2.31.2 and publish.

## 0.2.31.2 documentation refresh

- [x] Plan: compare the published tag and its planning recovery and completed Goal behavior with the public guides.
- [x] Task: update the README and bilingual manuals, and refresh the local sample gallery.
- [x] Verify: eight local documentation tests passed; inspected both completed Goal captures and checked screenshot freshness.
- [x] Complete: prepare and push the documentation update for review.

## Agent profile and dialog accessibility (#1255, #1256)

Trace: R-17, UC-03, QAS-21.

- [x] Plan: retain access to profile actions at reduced window height and show initial focus on keyboard-opened dialogs.
- [x] Task: separate the profile scroll region from its footer and distinguish pointer from keyboard activation.
- [x] Verify: reproduce both regressions and pass the focused local tests. In native macOS, confirm visible profile actions through scrolling and saving, as well as the initial focus ring and Escape restoring focus.
- [x] Complete: merge the two issue-linked PRs for 0.2.32.0.

## #1253 Clarify the advanced MCP JSON save action

Trace: R-90, UC-80, QAS-86.

- [x] Plan: make it clear that applying JSON saves the text already in the editor.
- [x] Task: update the English and Korean button, hint, confirmation, design preview, and manuals.
- [x] Verify: reproduce the label mismatch, check both locales, and exercise saving edited JSON through the existing handler.
- [x] Complete: merge the issue-linked PR for 0.2.32.0.

## 0.2.32.0 release

- [x] Plan: include the four-part version, MCP JSON save wording, agent profile actions, accessible focus, named chat input, and readable task titles (#1250, #1253, #1255–#1260).
- [x] Task: merge the issue PRs in order and update the shared release docs and sample UI gallery.
- [x] Verify: pass 132 local Rust tests and the local documentation, interface, and macOS packaging checks. The corrected [release workflow](https://github.com/neodamul/AgentConductor/actions/runs/48933577134) passed the batched platform validation and packaging for macOS and Windows.
- [x] Complete: publish [v0.2.32.0](https://github.com/neodamul/AgentConductor/releases/tag/v0.2.32.0). Verify the published macOS and Windows archives, internal checksums, source commit, and both HTML manuals. Close the release milestone and retain [0.2.33.0](https://github.com/neodamul/AgentConductor/milestone/44) for follow-up work.

### #1268 Repair the 0.2.32.0 design evidence

Trace: R-197, UC-188, QAS-195.

- [x] Plan: reproduce the release contract failure and trace the changed reference files and MCP text to #1257 and #1253.
- [x] Task: update the MCP design interaction check and regenerate the approved reference evidence using the existing capture runner.
- [x] Verify: pass 228 interaction checks in each of four viewport and theme combinations, regenerate 112 captures, and pass 34 contrast checks.
- [x] Complete: merge [PR #1269](https://github.com/neodamul/AgentConductor/pull/1269) and publish the verified replacement for the unpublished 0.2.32.0 tag. The initial [platform run](https://github.com/neodamul/AgentConductor/actions/runs/48929097088) preserved the contract failure evidence.

## #1270 CLI recovery guidance

Trace: R-110, UC-100, QAS-106.

- [x] Plan: distinguish an explicit stop from retryable verification failures and revisions in the existing CLI reference.
- [x] Task: describe the correct command and approval boundary in both languages and render the embedded manuals.
- [x] Verify: exercise both commands on isolated runs and check manual parity.
- [x] Complete: deliver the correction for 0.2.33.0.

## GitHub #1273 Correct UC-02 plan cardinality and separate it from concurrency

Trace: UC-02, R-53, QAS-45.

- [x] Plan: Separate plan size from the worker limit.
- [x] Task: Describe 1–12 tasks and up to three ready workers.
- [x] Verify: Check UC-02 and exercise 0, 1, 2, 12 and 13 tasks with plan_size.
- [x] Completed: Correct UC-02 plan cardinality and separate it from concurrency.

## GitHub #1274 Restore the R-43 messenger links in the architecture matrix

Trace: R-43, UC-61, UC-63, QAS-66, QAS-68.

- [x] Plan: Trace outbound notifications and authorized replies.
- [x] Task: Link the phase-specific scenarios, rules and decisions.
- [x] Verify: Check the R-43 matrix fields and identifier definitions.
- [x] Completed: Restore the R-43 messenger links in the architecture matrix.

## GitHub #1275 Link QAS-76 to metadata and project-folder requirements

Trace: R-78, R-80, QAS-76.

- [x] Plan: Trace shared metadata and history constraints.
- [x] Task: Link both requirements to the shared scenario and resource budget.
- [x] Verify: Check both rows independently for QAS-76 and NFR-05.
- [x] Completed: Link QAS-76 to metadata and project-folder requirements.

## GitHub #1276 Replace identifier-only evidence for CLI registration, I/O and quota recovery

Trace: UC-01, UC-09, QAS-05, QAS-09.

- [x] Plan: Separate structural checks from behavioral evidence.
- [x] Task: Identify tests for CLI arguments, I/O, saved profiles and recovery.
- [x] Verify: Exercise local fixtures and explicitly leave live subscriptions unverified.
- [x] Completed: Replace identifier-only evidence for CLI registration, I/O and quota recovery.

## GitHub #1277 Detect untraced issue headings in the implementation plan

Trace: R-13, QAS-14, DD-09.

- [x] Plan: Detect issue headings without the GitHub prefix.
- [x] Task: Trace 40 missing units and separate identifier parsing.
- [x] Verify: Exercise bare, grouped and parenthesized issue headings and a non-issue heading.
- [x] Completed: Detect untraced issue headings in the implementation plan.

## GitHub #1278 Restore the 300-line gate across source and test files

Trace: R-35, QAS-12, DD-41.

- [x] Plan: Reproduce 22 file-size violations at the required bound.
- [x] Task: Split production and test modules and cover CommonJS and ES modules.
- [x] Verify: Run the recursive layout gate, local regressions, formatting and Clippy.
- [x] Completed: Restore the 300-line gate across source and test files.

## GitHub #1272 Align QAS-08 and QAS-58 resource metrics and measure the release

Trace: R-65, QAS-08, QAS-58, NFR-05.

- [x] Plan: Resolve the conflicting RSS and physical memory criteria.
- [x] Task: Align the platform metrics and record release measurements.
- [x] Verify: Run three streams for ten minutes and sample an isolated idle workspace.
- [x] Completed: Align QAS-08 and QAS-58 resource metrics and measure the release.

## GitHub #1285 Package the current release executable

Trace: R-24, UC-17, QAS-18, DD-27.

- [x] Plan: identify why external Cargo targets silently select an older binary.
- [x] Task: pass the running executable explicitly and compare its embedded build revision with clean HEAD.
- [x] Verify: exercise a valid binary outside the default build directory and reject a stale revision before creating output.
- [x] Completed: document the exact-binary packaging contract and release command.

## Stable release 0.2.33.0

Trace: R-24, R-125, R-197, UC-17, QAS-18, DD-27.

- [x] Plan: resolve the release blocker and verify the milestone has no open work.
- [x] Task: synchronize version, README, release notes and both offline manuals.
- [x] Verify: macOS and Windows native regression and exact-package smoke jobs passed in [Release workflow 49139536579](https://github.com/neodamul/AgentConductor/actions/runs/49139536579).
- [x] Completed: confirm the [stable release](https://github.com/neodamul/AgentConductor/releases/tag/v0.2.33.0), both archive and binary checksums, both manifests and both offline manuals against the tagged source.

## GitHub #1288 Keep release smoke evidence per package

Trace: R-24, UC-17, QAS-18, DD-27.

- [x] Plan: reproduce lost or conflicting evidence when packaging successive revisions in one checkout.
- [x] Task: give each package its own smoke report and command log directory.
- [x] Verify: package clean commits `7deb164d` and `a4f08ac2` consecutively in the same macOS worktree. Both passed all four native smoke scenarios and produced 135 evidence files each. The first archive and all 135 files retained their SHA-256 digests after the second run.
- [x] Completed: record local verification and package-specific evidence in the packaged workflow wiki.

## GitHub #1290 Recover review after a refused start

Trace: UC-45, QAS-164, DD-178.

- [x] Plan: reproduce a missing test command that leaves the proposal in Starting.
- [x] Task: restore the reviewed proposal on pre-run failure, preserve partial evidence and show the error above approval.
- [x] Verify: test refusal across reopen, correction and approval, preservation of partial evidence, and three retries for lease contention.
- [x] Completed: record the recovery contract and include it in the 0.2.33.1 hotfix.

## Stable release 0.2.33.1

Trace: UC-45, QAS-18, QAS-164, DD-178.

- [x] Plan: backport the start recovery fix to the 0.2.33 release line.
- [x] Task: update the changelog, README and English and Korean offline manuals.
- [x] Verify: pass native regression and exact-package smoke tests on Windows x64 and macOS 15 arm64 in [the release workflow](https://github.com/neodamul/AgentConductor/actions/runs/49386252509). The first workflow caught a missing job snapshot on an accepted start. The corrected lifecycle passed all light and dark viewport combinations locally. The final run used macOS 15 arm64 and verified Chrome profile cleanup after graceful browser shutdown. The local full suite also exposed the separate Claude auth-before-project issue tracked in #1292.
- [x] Completed: verify the [stable release](https://github.com/neodamul/AgentConductor/releases/tag/v0.2.33.1), both archive and binary checksums, both source manifests and the bundled manuals against the tagged contents.

## GitHub #1293 Standardize centered popups

Trace: R-217 / BG-172 / SF-205 / UC-209 / FR-211 / NFR-98 / QAS-216 / DDR-64 / DD-233.

- [x] Plan: inventory the 27 centered popups and identify slide-overs separately.
- [x] Task: add a failing scroll and cancel regression, then apply the shared shell to the app and approved preview.
- [x] Verify: pass 81 compact geometry and cancellation cases, 12 preview structure checks, 220 popup parity comparisons across two themes and widths, and 24 focused Rust tests.
- [x] Completed: publish the verified change in PR #1294 and record the design decision in the wiki.

## #1295 Preserve nested target source paths in folder mode

Trace: R-124 / UC-114 / QAS-120 / DD-133.

- [x] Plan: trace exclusions across the snapshot, external Git history and apply paths.
- [x] Task: reproduce the failure and scope target exclusions to Cargo and Maven project directories.
- [x] Verify: pass 31 local tests, including shared and worktree approval, Cargo and Maven outputs, Python and Gradle sources, and a regular target file.
- [x] Completed: publish the verified fix and record the path policy in the ordinary-folders wiki.

## #1292 Validate the project before Claude auth preflight

Trace: R-145 / UC-135 / QAS-56 / DD-154.

- [x] Plan: trace the foreground quota call and its terminal and authentication subprocesses.
- [x] Task: reproduce the login-first behavior with a deterministic signed-out CLI, then validate the project first.
- [x] Verify: pass 22 local tests covering quota and layout, including empty, missing, non-directory and valid project paths. The authenticated-provider test was not run.
- [x] Completed: publish the verified correction for the 0.2.34.0 milestone.

## Stable release 0.2.34.0

- [x] Plan: confirm the milestone has no open issues and retain the published 0.2.33.1 tag.
- [x] Task: prepare the version, changelog, README, bilingual offline manuals and nine current UI images.
- [x] Repair the validation fixtures: connect the popup trace, verify recovery dialog geometry in Chrome, and compare the applied file text with Git CRLF checkout enabled.
- [ ] Verify: validate the exact tagged source and macOS and Windows packages.
- [ ] Completed: confirm stable publication, verify downloaded checksums and bundled manuals, and clean temporary files.

## #1299 Display phase-pause reasons above the feedback composer

Trace: R-160 / UC-150 / QAS-156 / DD-170.

- [x] Plan: reproduce the long pause reason in the task and coordinator composer footer.
- [x] Task: render one readable, bounded notice above the composer or approval footer.
- [x] Verify: pass six UI runtime checks, 14 Rust tests and 57 Python checks. At 960×640, the long reason wraps and scrolls, the task and coordinator hints remain, and the approval-only view keeps the notice.
- [x] Completed: publish the verified correction for 0.2.34.0.

## #1301 Recover a refused coordinator amendment

Trace: R-169 / UC-159 / QAS-165 / DD-179 / DD-180.

- [x] Plan: trace scope overlap, review application, charter drift and phase pause.
- [x] Task: coalesce same-task descendants and re-propose one refused amendment without partial application.
- [x] Verify: pass 54 Rust tests, 57 Python tests and the Room activity and pause checks. Cover parent scopes, cross-task refusal, one re-proposal, no partial application, undo and automatic repair limits.
- [x] Completed: publish the verified correction for 0.2.34.0.

## #1305 Show an outdated coordinator failure as history

Trace: DD-117.

- [x] Plan: compare the newest coordinator report with the run's current attempt; fold the phase status card.
- [x] Task: label a passed failure as an earlier report, start it folded, and add the shared disclosure to #phase-handoff.
- [x] Verify: the new Room regression fails before the fix; Room, handoff and design parity checks pass.
- [x] Completed: ship in 0.2.35.0.

## #1306 Offer a re-released version built from another commit

Trace: R-126 / DD-135.

- [x] Plan: compare the release archive's commit hash with the build commit when the versions are equal.
- [x] Task: status, CLI update and in-app install accept a rebuilt release; the dialog names it a new build.
- [x] Verify: unit cases for other commit, same commit, older version and unverified builds; the update dialog regression.
- [x] Completed: ship in 0.2.35.0.

## #1310 Show the tool input on request and decision rows

Trace: DD-32 / DD-177.

- [x] Plan: render control requests with their tool input; keep the recorded decision input parseable.
- [x] Task: tool request rows, decision rows with recovery for clipped records, a folded full input, and per-field shortening in the record.
- [x] Verify: the activity regression fails before the fix; a long input stays parseable; Room activity and decision checks pass.
- [x] Completed: ship in 0.2.35.0.

## #1314 Keep a new agent's default fallback out of its own quota group

Trace: R-26.

- [x] Plan: a new agent's default fallback (#1052) must pass the quota-group rule it is saved under.
- [x] Task: an untouched default in the new agent's own quota group moves to another group, or to none.
- [x] Verify: the new agent-dialog regression fails before the fix; the #1052 fallback and agent card checks pass.
- [x] Completed: ship in 0.2.35.0.

## 0.2.35.0 release preparation

- [x] Plan: release #1305 (PR #1307), #1306 (PR #1308), #1310 (PR #1311), #1314 (PR #1315) and the unpublished 0.2.34.0 changes, milestone 0.2.35.0.
- [x] Task: Cargo.toml is 0.2.35 with an empty hotfix.txt; CHANGELOG, README and manuals name 0.2.35.0; recapture the screens, then render the HTML manuals.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.2.35.0 and publish.

## #1316 Show a completed Goal's applied sources read-only

Trace: R-150 / DD-68.

- [x] Plan: fix #1316 (PR #1335), milestone 0.3.0.0.
- [x] Task: a read-only `mcp_applied` request returns the receipt's verified evidence; Preview imports stays enabled on a completed Goal with applied sources.
- [x] Verify: the completed-Goal runtime check (four theme/language runs) and `mcp_imports` cover read-only display, the lock without imports and tampered evidence.
- [x] Completed: ship in 0.3.0.0.

## #1317 Implement the remaining release walkthrough scenarios

Trace: DD-22 / DD-68 / DD-152.

- [x] Plan: fix #1317 (PR #1332), milestone 0.3.0.0.
- [x] Task: add the S1b–S10 steps, fixtures and coverage promotion.
- [x] Verify: a full walkthrough run on macOS; coverage 94 of 103 kinds with 3 planned and 6 exempt.
- [x] Completed: ship in 0.3.0.0.

## #1318 Keep the local open Goal when importing a workspace

Trace: DD-152.

- [x] Plan: fix #1318 (PR #1319), milestone 0.3.0.0.
- [x] Task: import keeps the selected local Goal.
- [x] Verify: the import regression.
- [x] Completed: ship in 0.3.0.0.

## #1320 Keep import backups out of Git status

Trace: DD-152.

- [x] Plan: fix #1320 (PR #1321), milestone 0.3.0.0.
- [x] Task: exclude `<goal>.bak` folders.
- [x] Verify: the import backup regression.
- [x] Completed: ship in 0.3.0.0.

## #1322 Hold the Room's composer controls until the run is loaded

Trace: DD-22 / DD-222.

- [x] Plan: fix #1322 (PR #1323), milestone 0.3.0.0.
- [x] Task: keep Stop and the composer disabled until the snapshot arrives.
- [x] Verify: the Room load regression.
- [x] Completed: ship in 0.3.0.0.

## #1324 Keep the startup revision current for Room actions

Trace: DD-22 / DD-222.

- [x] Plan: fix #1324 (PR #1325), milestone 0.3.0.0.
- [x] Task: refresh the revision after each Room-sent startup action.
- [x] Verify: the stale-revision regression.
- [x] Completed: ship in 0.3.0.0.

## #1326 Restore a rejected candidate in a shared Git workspace

Trace: DD-05 / DD-06.

- [x] Plan: fix #1326 (PR #1333), milestone 0.3.0.0.
- [x] Task: take the existing restore path for every shared-mode run.
- [x] Verify: `reject_shared_git` fails before the fix; folder and worktree reject tests pass.
- [x] Completed: ship in 0.3.0.0.

## #1327 Open the starting run after Approve and run

Trace: DD-22 / DD-222.

- [x] Plan: fix #1327 (PR #1328), milestone 0.3.0.0.
- [x] Task: select the starting run, not the last one.
- [x] Verify: the Approve-and-run regression.
- [x] Completed: ship in 0.3.0.0.

## #1329 Open the coordinator card from the Verify step

Trace: DD-117 / DD-222.

- [x] Plan: fix #1329 (PR #1330), milestone 0.3.0.0.
- [x] Task: the Verify tab calls the Room's coordinator selection.
- [x] Verify: `room_task_rows`.
- [x] Completed: ship in 0.3.0.0.

## #1331 Hold the automatic quota refresh during a decision

Trace: DD-32 / DD-135.

- [x] Plan: fix #1331 (PR #1334), milestone 0.3.0.0.
- [x] Task: skip the refresh while the decision dialog is open or a decision is sent.
- [x] Verify: `test_room_quota_decision` fails before the fix; the e2e tool step runs without retries.
- [x] Completed: ship in 0.3.0.0.

## 0.3.0.0 release preparation

- [x] Plan: release every open 0.3.0.0 issue (#1316–#1331, PRs #1319–#1335) as 0.3.0.0.
- [x] Task: Cargo.toml is 0.3.0 with an empty hotfix.txt; CHANGELOG, README and manuals name 0.3.0.0; recapture the screens, then render the HTML manuals.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.3.0.0 and publish.

## #1337 Restore applied imports when switching back to a completed Goal

Trace: R-150 / DD-68.

- [x] Plan: fix #1337 (PR #1338), milestone 0.3.1.0.
- [x] Task: Restore imports from the newest valid applied receipt whose Goal hash matches on Goal switch.
- [x] Verify: `project_goals` and `mcp_imports` regressions.
- [x] Completed: ship in 0.3.1.0.

## #1339 Sort the models tag newest first and hide Claude's default alias

Trace: DD-13.

- [x] Plan: fix #1339 (PR #1342), milestone 0.3.1.0.
- [x] Task: `acNewestModels` orders IDs by their version numbers and drops Claude `default`.
- [x] Verify: `test_models_tag_order`.
- [x] Completed: ship in 0.3.1.0.

## #1340 Verify custom CLI model IDs before offering them

Trace: DD-80.

- [x] Plan: fix #1340 (PR #1341), milestone 0.3.1.0.
- [x] Task: Probe each manual ID with a short run, keep checks per executable, and offer only verified IDs.
- [x] Verify: `custom_model_probe`, `cli_workflow`, `declarative_cli_profiles` and the catalog UI test.
- [x] Completed: ship in 0.3.1.0.

## #1343 Share step lessons within a workspace and promote app-wide ones

Trace: DD-174.

- [x] Plan: fix #1343 (PR #1344), milestone 0.3.1.0.
- [x] Task: Store lessons per workspace; the coordinator's `share_app_wide` promotes a lesson to every workspace.
- [x] Verify: `step_lessons` and `app_step_lessons`.
- [x] Completed: ship in 0.3.1.0.

## #1345 Skip MCP loading in worker CLI sessions that do not need it

Trace: DD-195.

- [x] Plan: fix #1345 (PR #1348), milestone 0.3.1.0.
- [x] Task: Per-agent `invocation.no_mcp` data; keep MCP when the task names MCP or a configured server.
- [x] Verify: `worker_mcp` and the agent settings and workflow suites.
- [x] Completed: ship in 0.3.1.0.

## #1346 Document how context reaches worker CLI sessions

Trace: DD-174 / DD-29.

- [x] Plan: fix #1346 (PR #1347), milestone 0.3.1.0.
- [x] Task: Add `docs/worker-context.md`.
- [x] Verify: The docs suites.
- [x] Completed: ship in 0.3.1.0.

## #1349 Judge the retry cutoff by the cut-off attempt

Trace: DD-136.

- [x] Plan: fix #1349 (PR #1350), milestone 0.3.1.0.
- [x] Task: Assert the first attempt's owner record (stopped, not timed out, under the limit) and print its evidence.
- [x] Verify: `endpoint_fallback`.
- [x] Completed: ship in 0.3.1.0.

## 0.3.1.0 release preparation

- [x] Plan: release every open 0.3.1.0 issue (#1337–#1349, PRs #1338–#1350) as 0.3.1.0.
- [x] Task: Cargo.toml is 0.3.1 with an empty hotfix.txt; CHANGELOG, README and manuals name 0.3.1.0; recapture the screens, then render the HTML manuals.
- [x] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [x] Complete: merge, tag v0.3.1.0 and publish.

## #1352 Re-verify custom CLI models

- [x] Plan: R-73 → BG-29 → SF-61 → UC-62 → FR-57/NFR-29 → QAS-67 → DD-80.
- [x] Task: carry explicit rechecks through the metadata queue and expose a per-profile timeout.
- [x] Verify: Rust metadata and CLI integration tests, browser dialog and picker, 61-second fixture with the default timeout, and a one-second timeout with an exact diagnostic.
- [x] Completed: attach the verified change to the 0.3.1.1 milestone through the issue-linked PR.

- [x] Windows follow-up from the #1352 review comment: build a portable CLI fixture and drive it through the native metadata requests. Verify two explicit passes, cache reuse, failed recheck replacement, and a one-second timeout followed by success at 15 seconds.
- [x] Local Windows evidence: x64 MSVC app and test harness in UTM Windows build 26300.9818. Both subprocess tests passed (6.79 seconds). The portable fixture also passed on macOS, along with the eight architecture trace checks. Run remote CI with the combined 0.3.1.1 release candidate.

## 0.3.1.1 hotfix preparation

- [x] Plan: release #1352 (PRs #1353, #1354), milestone 0.3.1.1, on top of 0.3.1.0.
- [x] Task: hotfix.txt is `1`; CHANGELOG, README and manuals name 0.3.1.1; recapture the screens, then render the HTML manuals.
- [ ] Verify: run `python3 scripts/check_screenshots.py` last, then the single release PR CI.
- [ ] Complete: merge, tag v0.3.1.1 and publish.
