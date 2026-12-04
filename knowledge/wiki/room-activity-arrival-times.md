# Room Activity arrival times

Room Activity keeps coordinator reports above a separately scrolling timeline. A report can be folded per Goal. The log identifies unread arrivals and offers a jump to rows below the current viewport.

Provider arrival time comes from the task event receipt. Coordinator judgments and changed workflow errors use timestamps recorded in SQLite in the same transaction as their audit entry. Integration tests carry their completion time. Older evidence without a recorded time displays a dash and an explanatory tooltip.

See the [approved preview](../../docs/design/activity-coordinator-report/preview.html) and [implementation plan](../../docs/07-implementation-plan.md).

For #1161, desktop WebViews that deny local storage still get a Goal-local fold state for the lifetime of the Room. The passive direct-write notice can be dismissed for that run. Since #1163, it shares the Room footer with the current task status. Both lines show their full text on hover or keyboard focus and clear when they no longer apply. External-edit warnings remain visible through the diagnostics path.
