# Resource measurements for v0.2.32.0

2026-12-13 · GitHub #1272 · macOS 27.2.1 arm64 · release commit 33be9b2a4a1d

Executable SHA-256
    625231a0a1f352f3cfde6b7891c350cb076de8272023dc55cdbeb9e19a6652ab

## QAS-08 under load

Three independent tasks ran in separate Git worktrees with one local mock CLI profile.
Each worker emitted a session event, then 6,000 numbered progress records at 100 ms intervals, wrote one file and returned a result.
The workers overlapped for 601.59 s. All 18,000 progress records were present in order.
All three Git diff checks succeeded. The run stopped at human approval and no merge took place.

The main process reached a sampled maximum of **7.83 MiB physical footprint** and 17.00 MiB RSS across 120 observations approximately five seconds apart.
The last sample was at 598.65 s. The 100 MiB limit applies to the main process.
The measurement excludes the mock workers and Git subprocesses. Sampling can miss short spikes.

## QAS-58 idle workspace

An isolated empty workspace opened with the release executable and a temporary home.
After a 12 s warm-up the sampler recorded cumulative CPU time and physical footprint three times.
The three WebKit processes were absent before launch and gone after closing the window.

| Seconds | Main MiB | GPU MiB | WebContent MiB | Networking MiB | Total MiB | Main CPU seconds |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 45.02 | 15.83 | 43.41 | 4.42 | 108.67 | 00.22 |
| 30 | 45.34 | 19.36 | 39.50 | 4.41 | 108.61 | 00.41 |
| 60 | 42.75 | 15.00 | 39.39 | 4.41 | 101.55 | 00.48 |

Using the nominal 30 s windows, the main process used 0.63% and 0.23% of one CPU core.
Both met the 1% idle target. The sum including helpers exceeded 100 MiB on all three samples.
This is a separate observation. NFR-05 sets no whole-window limit.

## Reproduction and limits

Use an empty Git repository, three disjoint paths, worktree mode and the approved plan digest.
Measure the running command with macOS footprint (phys_footprint) and ps (RSS and cumulative process time).
For idle measurements open ui-new with an isolated home, find the new WebKit helpers and verify their exit.
Divide each CPU time delta by wall time. The idle window is separate from the loaded CLI run.
The first interrupted load run was discarded. No live providers, private credentials or user projects were used.
Windows private working set and a populated workspace remain unmeasured. These results describe the named release only.
