//! GitHub #1230: the operator's native_callback switch also applies to the agent settings, so new plans skip the refusal.
use super::*;

impl Startup {
    /// Switches a full-access Claude agent of the agent list to the pinned callback; any other agent is left as is.
    pub(crate) fn use_native_callback(&self, agent: &str) -> Result<(), String> {
        let mut saved = self.saved.lock().map_err(|_| "startup settings poisoned")?;
        let mut next = saved.clone();
        let Some(profile) = next.config.profiles.iter_mut().find(|p| {
            p.id == agent
                && p.parser == crate::protocol::Provider::Claude
                && p.permission_mode == "full_access"
        }) else {
            return Ok(());
        };
        profile.permission_mode = "native_callback".into();
        profiles::derive_permission(profile);
        if profile.permission_mode != "native_callback" {
            return Ok(());
        }
        profiles::validate_profiles(&next.config.profiles)?;
        self.store(&next)?;
        *saved = next;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../tests/unit/permission_switch.rs"]
mod tests;
