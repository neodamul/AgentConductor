# Asynchronous metadata

DD-86 uses one transient metadata collector and a bounded durable queue, separate from planning. Global busy flags for catalog/quota jobs previously disabled unrelated controls. Background scheduling and observed catalogs are excluded from editable execution revision; execution settings and the exact reviewed plan remain bound. Catalog profiles are snapshotted privately per query, compared before merge and never overwrite newer registrations or changes. The edit dialog opens before executable resolution; delayed results apply only if the same dialog/input remain unchanged. No new dependency or service is introduced.

Invalid catalogs and metadata bookkeeping failures become durable failed observations, preserving Snapshot and Save across restart. A new admitted query clears that failure; live child ownership is retained. Evidence: tests/metadata_failure.rs.

## Startup advancement (#1114)

Startup and Room requests coalesce background advancement. Plan and metadata observations, Git discovery and phase preparation run before taking the settings mutex. The worker rechecks saved state before it commits, so a concurrent Save can proceed and cannot be overwritten by stale results. Snapshots report a terminal catalog or generated plan as settling until the worker publishes the result. Disposable metadata inventory and removal run outside the settings lock. Use the channel-barrier test in `tests/unit/startup_advance.rs` for the Save contract and the Phase runtime tests for automatic progression.
