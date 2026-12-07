# Windows process identity

Related: [process outcomes](process-outcomes.md), [Goal row actions](goal-row-actions.md), and [live session inventory](live-session-inventory.md).

## PID reuse and retained jobs

Windows can assign a completed worker's PID to a different process. An existence check by PID alone can leave AgentConductor blocking an update or Goal deletion because an unrelated process is currently using that number.

DD-36 now records the process creation FILETIME with the PID. The creation time is queried on the original process handle when the worker is launched. A quiescence probe opens the current process once and checks its wait state and identity through that handle. Matching live processes and inconclusive probes retain the guard. The probe does not signal or terminate the process.

Legacy files may omit the creation time. A valid terminal record with a numeric exit can use its last write time as an upper bound on when its original process existed. A live process created strictly after that bound has reused the PID. Other legacy live or ambiguous records retain the existing guard. Unix still checks the process and its process group.

A terminal startup wait result is stronger than a later lookup of the numeric
PID. A retained record last written before the current system boot is stale
for startup checks. Phase continuation and update share these rules and their
digest-bound acknowledgement for inconclusive terminal records (#1203). A live
or unclassified process record without terminal evidence remains protected.

Windows regression coverage uses a known live PID, substitutes a recorded creation time, and checks that the live process survives. Goal deletion also exercises retained failed records in both the run and the startup job directories.
