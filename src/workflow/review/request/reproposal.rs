use super::*;

/// DD-132: review as the run's recorded coordinator, which need not be a task agent.
pub(in crate::workflow) async fn review_as(
    dir: &Path,
    profile: AgentProfile,
) -> Result<crate::coordinator::ReviewProposal, String> {
    let id = profile.id.clone();
    let result = review_with(
        dir,
        &id,
        Some(profile.clone()),
        true,
        None,
        RepairPass::First,
    )
    .await?;
    if let Some(reason) = result.refusal {
        return Ok(review_with(
            dir,
            &id,
            Some(profile),
            true,
            None,
            RepairPass::Retry(&reason),
        )
        .await?
        .proposal);
    }
    Ok(result.proposal)
}
