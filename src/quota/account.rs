//! GitHub #1228: one login answers for every workspace, so a snapshot is shared per account.
use super::*;
use std::path::{Path, PathBuf};

/// The app data folder that holds every saved workspace; folders outside it never share.
fn data_dir() -> Option<PathBuf> {
    crate::desktop::workspace()
        .ok()?
        .parent()?
        .canonicalize()
        .ok()
}

/// The shared cache, only for a path inside the app data folder (test fixtures stay isolated).
fn cache_for(place: &Path) -> Option<PathBuf> {
    let data = data_dir()?;
    place
        .canonicalize()
        .ok()?
        .starts_with(&data)
        .then(|| data.join("quota.sqlite"))
}

/// The CLI executable and its environment (config dir) name the login, not the profile id.
fn account_key(profile: &crate::plan::AgentProfile) -> Result<String, String> {
    let account = serde_json::json!({"parser":profile.parser,"executable":profile.executable,"environment":profile.environment,"quota_command":profile.quota_command});
    Ok(format!(
        "quota-account/{}",
        crate::workflow::digest(&serde_json::to_vec(&account).map_err(|e| e.to_string())?)
    ))
}

/// Best effort: the workspace or run store already holds the snapshot, so a shared-cache failure loses nothing.
pub(super) fn share(place: &Path, profile: &crate::plan::AgentProfile, snapshot: &Snapshot) {
    let Some(path) = cache_for(place) else { return };
    let Ok(key) = account_key(profile) else {
        return;
    };
    if let Ok(mut store) = crate::state::Store::open(path) {
        let _ = store.record(
            &key,
            &serde_json::json!({"snapshot":snapshot}),
            "Account quota metadata shared across workspaces",
        );
    }
}

/// The shared snapshot when it is newer than `value`; otherwise (or on a cache error) `value` unchanged.
pub fn with_account(
    value: Value,
    profile: &crate::plan::AgentProfile,
    now: i64,
    place: &Path,
) -> Value {
    newer(&value, profile, now, place)
        .ok()
        .flatten()
        .unwrap_or(value)
}

fn newer(
    value: &Value,
    profile: &crate::plan::AgentProfile,
    now: i64,
    place: &Path,
) -> Result<Option<Value>, String> {
    let Some(path) = cache_for(place) else {
        return Ok(None);
    };
    let Some(store) = workspace_cache(&path)? else {
        return Ok(None);
    };
    let Some(document) = store.optional_document(&account_key(profile)?)? else {
        return Ok(None);
    };
    let snapshot: Snapshot =
        serde_json::from_value(document["snapshot"].clone()).map_err(|e| e.to_string())?;
    if snapshot.observed_at <= value["observed_at"].as_i64().unwrap_or(0) {
        return Ok(None);
    }
    let mut shared = view_value(&snapshot, profile, now)?;
    if let Some(minutes) = value.get("refresh_minutes") {
        shared["refresh_minutes"] = minutes.clone();
    }
    Ok(Some(shared))
}
