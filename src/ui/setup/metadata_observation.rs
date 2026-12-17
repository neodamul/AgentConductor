use super::*;
use serde_json::Value;

pub(in crate::ui::setup) struct MetadataObservation {
    pub(super) job: Value,
    pub(super) catalog: Option<ObservedCatalog>,
}

pub(super) struct ObservedCatalog {
    agent: String,
    profile: Option<AgentProfile>,
    permission: Option<Value>,
}

pub(in crate::ui::setup) enum MetadataAudit {
    Failure(Value),
    Permission { agent: String, evidence: Value },
}

impl MetadataAudit {
    pub(in crate::ui::setup) fn record(self, root: &Path) -> Result<(), String> {
        let mut store = crate::state::Store::open(root.join("state.sqlite"))?;
        match self {
            Self::Failure(failure) => store.record(
                "metadata_failure",
                &failure,
                messages::text("native.metadata_failed_without_blocking_workspace_controls"),
            ),
            Self::Permission { agent, evidence } => store.record(
                &format!("claude_permission/{agent}"),
                &evidence,
                "Effective Claude permission mode observed without generation",
            ),
        }
    }
}

impl Startup {
    pub(in crate::ui::setup) fn observe_metadata(
        &self,
        saved: &Saved,
    ) -> Result<MetadataObservation, String> {
        let job = self.quota_job(saved)?;
        let catalog = if let Some(stored) = &saved.quota_job
            && saved.metadata_settled.as_ref() != Some(&stored.id)
            && let Some(agent) = stored.operation.strip_prefix("catalog:")
            && job["state"] == "completed"
        {
            let path = saved
                .metadata_input
                .as_ref()
                .ok_or_else(|| messages::text("native.model_query_input_missing").to_string())?;
            let profiles: Vec<AgentProfile> = read(path).map_err(|_| {
                messages::text(
                    "native.model_query_result_unavailable_inspect_retained_metadata_logs",
                )
                .to_string()
            })?;
            let profile = profiles.into_iter().find(|profile| profile.id == agent);
            let mut permission = None;
            if let Some(observed) = &profile {
                if let Some(catalog) = &observed.catalog {
                    validate_catalog(catalog)?;
                }
                if observed.parser == crate::protocol::Provider::Claude
                    && let Some(path) = path
                        .parent()
                        .map(|dir| dir.join("discovery/permission.json"))
                    && path.exists()
                {
                    permission = Some(read(&path)?);
                }
            }
            Some(ObservedCatalog {
                agent: agent.to_owned(),
                profile,
                permission,
            })
        } else {
            None
        };
        Ok(MetadataObservation { job, catalog })
    }

    pub(super) fn apply_catalog(
        &self,
        saved: &mut Saved,
        catalog: ObservedCatalog,
        audit: &mut Option<MetadataAudit>,
    ) -> Result<(), String> {
        if let Some(current) = saved
            .config
            .profiles
            .iter_mut()
            .find(|p| p.id == catalog.agent)
            && let Some(observed) = catalog.profile
            && observed.catalog.as_ref().is_none_or(|result| {
                result.origin != crate::plan::CatalogOrigin::Manual
                    || (current.model_probe_timeout_seconds == observed.model_probe_timeout_seconds
                        && current
                            .catalog
                            .as_ref()
                            .is_some_and(|latest| latest.models == result.models))
            })
            && profiles::execution_view(std::slice::from_ref(current))?
                == profiles::execution_view(std::slice::from_ref(&observed))?
        {
            if let Some(evidence) = catalog.permission {
                *audit = Some(MetadataAudit::Permission {
                    agent: catalog.agent,
                    evidence,
                });
            }
            current.catalog = observed.catalog;
        }
        Ok(())
    }
}
