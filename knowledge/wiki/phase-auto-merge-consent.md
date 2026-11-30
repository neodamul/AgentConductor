# Automatic Phase merge consent

Source: [GitHub #1130](https://github.com/neodamul/AgentConductor/issues/1130),
DD-62 and DD-177.

The planning checkbox authorizes automatic merge for the exact executed plan
and verified candidate. An accepting review keeps that consent valid when the
plan digest and evidence still match. A blocking, incomplete, or failed review
requires operator action. Verified automatic merge and the next planning job
append timestamped events to Activity. A stopped chain records its reason on
the current run so the Room can show it after reopening.

The first-Phase regression uses the same saved checkbox and exact-plan start
requests as the desktop. It verifies automatic merge and next-plan readiness,
operator approval when disabled, and a retained reason on verification failure.
