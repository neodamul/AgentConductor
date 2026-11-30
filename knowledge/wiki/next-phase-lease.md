# Next Phase after merge

Source: [GitHub #1127](https://github.com/neodamul/AgentConductor/issues/1127), DD-62 and DD-71.

A completed report can appear before merge publishes Goal progress and releases
its run and repository leases. Before automatic planning, verify that the report
belongs to the active proposal, the preceding job and its leases are released,
and persisted progress points to a different unfinished Phase. A subsequent
startup refresh reevaluates missing prerequisites. This avoids launching a
planner against the Phase that just finished or consuming the planner's lease
wait while the merge is still finishing.
