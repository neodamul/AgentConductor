//! Select a coordinator per invocation without changing the saved profile or plan.
use crate::{availability::Restriction, plan::AgentProfile, state::Store};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
};

#[derive(Clone, Copy)]
pub enum Purpose {
    Planning,
    Chat,
    Review,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Switch {
    pub from: String,
    pub to: String,
    pub reason: String,
    pub available_at: Option<i64>,
}

pub struct Selection {
    pub profile: AgentProfile,
    pub switch: Option<Switch>,
}

pub struct Chain {
    primary: AgentProfile,
    profiles: Vec<AgentProfile>,
    restrictions: BTreeMap<String, Restriction>,
    purpose: Purpose,
    now: i64,
    cache_path: std::path::PathBuf,
}

impl Chain {
    pub fn workspace(
        root: &Path,
        profiles: &[AgentProfile],
        primary: &AgentProfile,
        purpose: Purpose,
    ) -> Result<Self, String> {
        let cache_path = root.join("quota.sqlite");
        let cache = crate::quota::workspace_cache(&cache_path)?;
        Self::new(profiles, primary, purpose, cache_path, |profile, now| {
            let Some(store) = &cache else { return Ok(None) };
            let view = crate::quota::stored(store, profile, now)?;
            restriction(store, profile, &view, now)
        })
    }

    pub(crate) fn run(
        dir: &Path,
        report: &crate::workflow::Report,
        primary: &AgentProfile,
    ) -> Result<Self, String> {
        let cache_path = dir.join("state.sqlite");
        let store = Store::open(&cache_path)?;
        Self::new(
            &report.plan.agents,
            primary,
            Purpose::Review,
            cache_path,
            |profile, now| {
                let view = crate::quota::stored_for_run(&store, profile, now, dir)?;
                let current = restriction(&store, profile, &view, now)?;
                if let Some(recorded) = report.account_restrictions.get(profile.quota_key()) {
                    if active(recorded, now)
                        && (recorded.source == "manual_schedule"
                            || (current.is_none() && !newer_available(&view, recorded.observed_at)))
                    {
                        return Ok(Some(recorded.clone()));
                    }
                } else if current.is_none()
                    && report
                        .tasks
                        .iter()
                        .zip(&report.plan.tasks)
                        .any(|(state, task)| {
                            state.status == "waiting_availability"
                                && report.plan.agents.iter().any(|agent| {
                                    agent.id == task.agent
                                        && agent.quota_key() == profile.quota_key()
                                })
                        })
                {
                    return Ok(Some(Restriction {
                        available_at: None,
                        observed_at: now,
                        reason: "room.account_quota_exhausted".into(),
                        source: "task_wait".into(),
                    }));
                }
                Ok(current)
            },
        )
    }

    fn new(
        profiles: &[AgentProfile],
        primary: &AgentProfile,
        purpose: Purpose,
        cache_path: std::path::PathBuf,
        mut restricted: impl FnMut(&AgentProfile, i64) -> Result<Option<Restriction>, String>,
    ) -> Result<Self, String> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs() as i64;
        let mut restrictions = BTreeMap::new();
        for profile in std::iter::once(primary).chain(profiles) {
            if let Some(restriction) = restricted(profile, now)? {
                let prior = restrictions
                    .entry(profile.quota_key().to_owned())
                    .or_insert_with(|| restriction.clone());
                if prior.observed_at < restriction.observed_at {
                    *prior = restriction;
                }
            }
        }
        Ok(Self {
            primary: primary.clone(),
            profiles: profiles.to_vec(),
            restrictions,
            purpose,
            now,
            cache_path,
        })
    }

    pub fn select(&self) -> Result<Selection, String> {
        let Some(restriction) = self.restrictions.get(self.primary.quota_key()) else {
            self.args(&self.primary)?;
            return Ok(Selection {
                profile: self.primary.clone(),
                switch: None,
            });
        };

        let mut seen = HashSet::from([self.primary.id.as_str()]);
        let mut next = self.primary.fallback.as_ref();
        while let Some(policy) = next {
            let Some(target) = self
                .profiles
                .iter()
                .find(|profile| profile.id == policy.agent)
            else {
                break;
            };
            if !seen.insert(target.id.as_str()) {
                break;
            }
            next = target.fallback.as_ref();
            if self.restrictions.contains_key(target.quota_key()) {
                continue;
            }
            let mut profile = target.clone();
            if let Some(model) = &policy.model {
                if profile.validate_model(model).is_err() {
                    continue;
                }
                profile.coordinator_model = Some(model.clone());
            }
            if self.args(&profile).is_ok() {
                return Ok(Selection {
                    switch: Some(Switch {
                        from: self.primary.id.clone(),
                        to: profile.id.clone(),
                        reason: reason(restriction),
                        available_at: restriction.available_at,
                    }),
                    profile,
                });
            }
        }
        let action = match self.purpose {
            Purpose::Planning => "planning",
            Purpose::Chat => "chat",
            Purpose::Review => "review",
        };
        Err(format!(
            "{action} coordinator account is restricted; schedule or choose another registered coordinator"
        ))
    }

    fn args(&self, profile: &AgentProfile) -> Result<Vec<String>, String> {
        match self.purpose {
            Purpose::Planning => super::planning_args(profile, "{task_file}"),
            Purpose::Chat | Purpose::Review => super::read_only_args(profile, "prompt.txt"),
        }
    }

    pub(crate) fn observe(
        &mut self,
        profile: &AgentProfile,
        mut restriction: Restriction,
    ) -> Result<(), String> {
        restriction.reason = reason(&restriction);
        Store::open(&self.cache_path)?.record(
            &cache_key(profile),
            &serde_json::to_value(&restriction).map_err(|e| e.to_string())?,
            "Coordinator reported an account or service restriction",
        )?;
        self.restrictions
            .insert(profile.quota_key().into(), restriction);
        Ok(())
    }

    pub(crate) fn now(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(self.now, |elapsed| elapsed.as_secs() as i64)
    }
}

fn active(restriction: &Restriction, now: i64) -> bool {
    restriction.available_at.is_none_or(|at| at > now)
}

fn reason(restriction: &Restriction) -> String {
    let text = restriction.reason.to_ascii_lowercase();
    if restriction.source == "unreachable" {
        "unreachable"
    } else if text.contains("rate_limit") || text.contains("rate limit") || text.contains("429") {
        "rate_limit"
    } else if restriction.source == "transient_capacity"
        || text.contains("unavailable")
        || text.contains("overloaded")
        || text.contains("503")
    {
        "unavailable"
    } else {
        "account_limit"
    }
    .into()
}

fn cache_key(profile: &AgentProfile) -> String {
    format!(
        "coordinator-quota/{}",
        crate::workflow::digest(profile.quota_key().as_bytes())
    )
}

fn restriction(
    store: &Store,
    profile: &AgentProfile,
    view: &serde_json::Value,
    now: i64,
) -> Result<Option<Restriction>, String> {
    let quota = crate::quota::restriction(view, now).or_else(|| individual_budget_limit(view, now));
    if quota.is_some() {
        return Ok(quota);
    }
    Ok(store
        .optional_document(&cache_key(profile))?
        .and_then(|value| serde_json::from_value::<Restriction>(value).ok())
        .filter(|r| {
            active(r, now)
                && r.observed_at <= now
                && (r.available_at.is_some() || now - r.observed_at <= 300)
                && !newer_available(view, r.observed_at)
        }))
}

fn newer_available(view: &serde_json::Value, previous: i64) -> bool {
    view["status"] == "available" && view["observed_at"].as_i64().is_some_and(|at| at > previous)
}

pub(crate) use super::{endpoint_retry::process_restriction, invoke::run_read_only};

fn individual_budget_limit(view: &serde_json::Value, now: i64) -> Option<Restriction> {
    if view["status"] != "available" {
        return None;
    }
    let budget = view["budgets"].as_array()?.iter().find(|budget| {
        budget["scope"] == "individual"
            && budget["unlimited"] == false
            && budget["remaining_percent"].as_f64() == Some(0.0)
    })?;
    Some(Restriction {
        observed_at: view["observed_at"].as_i64()?,
        available_at: budget["resets_at"].as_i64().filter(|reset| *reset > now),
        reason: "room.account_quota_exhausted".into(),
        source: "quota_observation".into(),
    })
}
