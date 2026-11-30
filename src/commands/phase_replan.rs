//! Internal background worker, invoked only from the local workspace coordinator.
pub(super) fn execute(args: &[String]) -> Option<Result<(), String>> {
    let [kind, path] = args else {
        return None;
    };
    if kind == "phase-auto-merge" {
        return Some((|| {
            let dir = std::path::Path::new(path);
            if agentconductor::workflow::automatic_merge(dir)? {
                return Ok(());
            }
            let review = agentconductor::workflow::load(dir)
                .is_ok_and(|report| agentconductor::workflow::automatic_review_blocked(&report));
            let reason = agentconductor::ui::messages::text(if review {
                "native.automatic_merge_paused_review"
            } else {
                "native.automatic_merge_paused_gate"
            });
            // Covers a missing consent receipt and a guarded review decline.
            agentconductor::workflow::record_phase_automation(dir, "paused", None, reason);
            Err(reason.into())
        })());
    }
    if kind != "phase-replan" {
        return None;
    }
    Some((|| {
        let request: agentconductor::phase_replan::Request =
            serde_json::from_slice(&agentconductor::mcp::load(std::path::Path::new(path))?)
                .map_err(|e| e.to_string())?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        runtime.block_on(agentconductor::phase_replan::generate(request))
    })())
}
