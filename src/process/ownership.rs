use super::sync_directory;
#[cfg(windows)]
use super::windows_job;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Ownership {
    pub coordinator_pid: u32,
    pub pid: Option<u32>,
    pub process_group: Option<i32>,
    /// Windows FILETIME identity captured from the original process handle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_created_at: Option<u64>,
    pub phase: String,
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub termination_signal: Option<i32>,
    pub stopped: bool,
    pub timed_out: bool,
}

impl Ownership {
    #[cfg(unix)]
    pub fn ensure_quiescent(&self) -> Result<(), String> {
        if self.phase == "not_spawned" && self.pid.is_none() && self.process_group.is_none() {
            return Ok(());
        }
        if !matches!(self.phase.as_str(), "running" | "terminal") {
            return Err("ambiguous process ownership; manual investigation required".into());
        }
        let pid = self
            .pid
            .filter(|id| *id > 0 && *id <= i32::MAX as u32)
            .ok_or("invalid or missing owned PID")? as i32;
        if self.process_group != Some(pid) {
            return Err("invalid or missing owned process group".into());
        }
        for target in [pid, -pid] {
            // SAFETY: kill with signal 0 only probes for existence; `target` is a validated PID or its negation and no memory is passed.
            if unsafe { libc::kill(target, 0) } == 0 {
                return Err("owned process or group is still present; recovery refused".into());
            }
            if std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH) {
                return Err("cannot prove owned process absence; recovery refused".into());
            }
        }
        Ok(())
    }

    #[cfg(windows)]
    pub fn ensure_quiescent(&self) -> Result<(), String> {
        self.ensure_windows_quiescent(None)
    }

    pub(crate) fn ensure_startup_quiescent_at(&self, path: &std::path::Path) -> Result<(), String> {
        // The startup broker records this only after waiting for the original child.
        if self.phase == "terminal"
            && (self.exit_code.is_some() || self.termination_signal.is_some())
            && self.pid.is_some_and(|id| id > 0 && id <= i32::MAX as u32)
            && self.process_group == self.pid.map(|id| id as i32)
        {
            return Ok(());
        }
        if std::fs::symlink_metadata(path)
            .ok()
            .filter(|meta| meta.is_file() && crate::folder::ordinary(meta))
            .and_then(|meta| meta.modified().ok())
            .zip(super::boot_time::boot_time())
            .is_some_and(|(written, boot)| {
                boot.duration_since(written)
                    .is_ok_and(|age| age >= std::time::Duration::from_secs(1))
            })
        {
            return Ok(());
        }
        self.ensure_quiescent_at(path)
    }

    /// Checks a persisted owner, including terminal records written before identity was recorded.
    pub fn ensure_quiescent_at(&self, path: &std::path::Path) -> Result<(), String> {
        #[cfg(windows)]
        return self.ensure_windows_quiescent(Some(path));
        #[cfg(unix)]
        {
            let _ = path;
            self.ensure_quiescent()
        }
    }

    #[cfg(windows)]
    fn ensure_windows_quiescent(&self, path: Option<&std::path::Path>) -> Result<(), String> {
        use std::os::windows::fs::MetadataExt;

        if self.phase == "not_spawned" && self.pid.is_none() && self.process_group.is_none() {
            return Ok(());
        }
        if !matches!(self.phase.as_str(), "running" | "terminal") {
            return Err("ambiguous process ownership; manual investigation required".into());
        }
        let pid = self
            .pid
            .filter(|id| *id > 0 && *id <= i32::MAX as u32)
            .ok_or("invalid or missing owned PID")?;
        if self.process_group != Some(pid as i32) {
            return Err("invalid or missing owned process group".into());
        }
        let evidence = match self.process_created_at {
            Some(created) => windows_job::Identity::CreatedAt(created),
            None if self.phase == "terminal" && self.exit_code.is_some() => path
                .and_then(|path| std::fs::symlink_metadata(path).ok())
                .filter(|meta| meta.is_file() && crate::folder::ordinary(meta))
                .map(|meta| windows_job::Identity::ExitedBy(meta.last_write_time()))
                .unwrap_or(windows_job::Identity::Unknown),
            None => windows_job::Identity::Unknown,
        };
        // Job members die with the job handle, so the root's absence proves quiescence.
        if !windows_job::process_absent(pid, evidence)? {
            return Err("owned process or group is still present; recovery refused".into());
        }
        Ok(())
    }
}

pub(crate) fn record_owner(dir: &std::path::Path, owner: &Ownership) -> Result<(), String> {
    use std::io::Write;
    let pending = dir.join("owner.pending");
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&pending)
        .map_err(|e| format!("create process ownership record: {e}"))?;
    file.write_all(&serde_json::to_vec(owner).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    std::fs::rename(pending, dir.join("owner.json")).map_err(|e| e.to_string())?;
    sync_directory(dir)
}
