use crate::{
    plan::AgentProfile,
    process::{self, ProcessResult, ProcessSpec},
};
use std::{path::Path, time::Duration};

pub async fn run(
    profile: &AgentProfile,
    args: Vec<String>,
    prompt: &str,
    timeout: Duration,
    snapshot: (&crate::git::Repository, &str, &Path),
    log_dir: &Path,
    stop_file: &Path,
) -> Result<ProcessResult, String> {
    snapshot.0.export_tree(snapshot.1, snapshot.2)?;
    let process = process::run_until(
        ProcessSpec {
            executable: profile.executable.clone().into(),
            args,
            cwd: snapshot.2.to_path_buf(),
            input: if profile.input_mode == crate::adapters::InputMode::Stdin {
                prompt.as_bytes().to_vec()
            } else {
                vec![]
            },
            log_dir: log_dir.to_path_buf(),
            timeout,
            signal_grace: Duration::from_secs(5),
            environment: profile.environment.clone(),
        },
        Some(stop_file.to_path_buf()),
    )
    .await;
    cleanup_snapshot(snapshot.2).await;
    process
}

async fn cleanup_snapshot(path: &Path) {
    for delay in [Some(25), Some(75), None] {
        match tokio::fs::remove_dir_all(path).await {
            Ok(()) => return,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => match delay {
                Some(ms) => tokio::time::sleep(Duration::from_millis(ms)).await,
                None => eprintln!(
                    "Planning snapshot cleanup deferred at {}: {error}",
                    path.display()
                ),
            },
        }
    }
}

pub struct PlanningRun<'a> {
    pub git: &'a crate::git::Repository,
    pub base: &'a str,
    pub dir: &'a Path,
    pub contract: &'a serde_json::Value,
}

impl PlanningRun<'_> {
    pub async fn call(
        &self,
        chain: &mut crate::coordinator::fallback::Chain,
        prompt: &str,
        log_name: &str,
    ) -> Result<(crate::coordinator::fallback::Selection, ProcessResult), String> {
        let task_file = self.dir.join("prompt.txt");
        let schema = self.dir.join("output-schema.json");
        let stop = self.dir.with_extension("stop.request");
        let started = std::time::Instant::now();
        let mut attempt = 0;
        loop {
            let selected = chain.select()?;
            let profile = &selected.profile;
            let mut args = crate::coordinator::planning_args(profile, "{task_file}")?;
            super::schema::bind(profile.parser, &mut args, self.contract, &schema)?;
            for arg in &mut args {
                *arg = arg.replace(
                    "{task_file}",
                    task_file.to_str().ok_or("non-UTF8 task path")?,
                );
            }
            let args = crate::adapters::direct_folder_args(profile.parser, args)?;
            let logs = self.dir.join(if attempt == 0 {
                log_name.into()
            } else {
                format!("{log_name}-fallback-{attempt}")
            });
            let snapshot = self.dir.join("snapshot");
            let snapshot = match std::fs::symlink_metadata(&snapshot) {
                // A retained snapshot belongs to the previous invocation.
                Ok(_) => self
                    .dir
                    .join(format!("snapshot-{}", crate::native_guard::session_id()?)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => snapshot,
                Err(error) => return Err(error.to_string()),
            };
            let result = run(
                profile,
                args,
                prompt,
                Duration::from_secs(1800)
                    .checked_sub(started.elapsed())
                    .ok_or("planning coordinator timed out")?,
                (self.git, self.base, &snapshot),
                &logs,
                &stop,
            )
            .await?;
            if let Some(decision) = crate::coordinator::fallback::process_failure(
                profile,
                &result,
                chain.now(),
                crate::failure_policy::Stage::Coordinator,
            ) {
                let error = crate::coordinator::failure("planning coordinator", &result);
                if decision.action == crate::failure_policy::Action::Block {
                    return Err(decision.detail(&error));
                }
                if let Some(restriction) = decision.restriction {
                    chain.observe(profile, restriction)?;
                    if chain.select().is_err() || stop.exists() {
                        return Err(error);
                    }
                    attempt += 1;
                    continue;
                }
            }
            if result.exit_code != Some(0) || result.timed_out || result.stopped {
                return Err(crate::coordinator::failure("planning coordinator", &result));
            }
            return Ok((selected, result));
        }
    }
}
