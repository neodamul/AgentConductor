use super::fallback::{Chain, Selection};
use super::*;
use crate::failure_policy::{
    Action, Attempts, Kind, Observation, Stage, first_rewrite, policy_for,
};

fn current_unix_time() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs() as i64)
}

pub async fn run_json(
    profile: &AgentProfile,
    cwd: &Path,
    dir: &Path,
    prompt: &str,
    field: &str,
    stop_file: Option<PathBuf>,
) -> Result<Value, String> {
    run_json_within(
        profile,
        cwd,
        dir,
        prompt,
        field,
        stop_file,
        Duration::from_secs(1800),
    )
    .await
}

pub async fn run_json_within(
    profile: &AgentProfile,
    cwd: &Path,
    dir: &Path,
    prompt: &str,
    field: &str,
    stop_file: Option<PathBuf>,
    timeout: Duration,
) -> Result<Value, String> {
    run_json_attempt(
        profile,
        JsonRun {
            cwd,
            dir,
            prompt,
            field,
            stop_file,
            timeout,
        },
        None,
        false,
    )
    .await
}

pub(crate) struct JsonRun<'a> {
    pub cwd: &'a Path,
    pub dir: &'a Path,
    pub prompt: &'a str,
    pub field: &'a str,
    pub stop_file: Option<PathBuf>,
    pub timeout: Duration,
}

pub(super) async fn run_json_attempt(
    profile: &AgentProfile,
    request: JsonRun<'_>,
    mut capture: Option<(&mut Option<crate::availability::Restriction>, i64)>,
    goal_rewrite: bool,
) -> Result<Value, String> {
    let JsonRun {
        cwd,
        dir,
        prompt,
        field,
        stop_file,
        timeout,
    } = request;
    if prompt.len() > 128 * 1024 {
        return Err("coordinator prompt exceeds 128 KiB".into());
    }
    let task_file = dir.join("prompt.txt");
    let cli_task_file = PathBuf::from(crate::git::git_path(task_file.as_os_str()));
    let args = args::read_only_args_with_tools(
        profile,
        cli_task_file
            .to_str()
            .ok_or("non-UTF8 coordinator context path")?,
        if goal_rewrite { "" } else { "Read,Grep,Glob" },
    )?;
    let args = if !cwd.join(".git").exists() {
        adapters::direct_folder_args(profile.parser, args)?
    } else {
        args
    };
    fs::create_dir(dir).map_err(|e| e.to_string())?;
    fs::write(&task_file, prompt).map_err(|e| e.to_string())?;
    let mut prompt = prompt.to_string();
    let mut attempts = Attempts {
        goal_rewrite,
        ..Attempts::default()
    };
    let policy = policy_for(profile);
    let began = std::time::Instant::now();
    let signal_grace = if goal_rewrite {
        timeout.min(Duration::from_secs(20)) / 20
    } else {
        Duration::from_secs(5)
    };
    // A model "at capacity" is momentary (user decision 2026-10-14): ask again after a short
    // pause, at most three times, keeping each earlier attempt's logs.
    loop {
        let first_rewrite = first_rewrite(attempts);
        let attempt_timeout = if goal_rewrite {
            let remaining = timeout.saturating_sub(began.elapsed() + 2 * signal_grace);
            if remaining.is_zero() {
                return Err("coordinator failed (timed out)".into());
            }
            if first_rewrite {
                // Leave enough of the same budget for a fresh attempt.
                remaining.mul_f64(0.55)
            } else {
                remaining
            }
        } else {
            timeout
        };
        let spec = ProcessSpec {
            executable: profile.executable.clone().into(),
            args: args.clone(),
            cwd: cwd.into(),
            input: if profile.input_mode == InputMode::Stdin {
                prompt.as_bytes().to_vec()
            } else {
                vec![]
            },
            log_dir: dir.join("process"),
            timeout: attempt_timeout,
            signal_grace,
            environment: profile.environment.clone(),
        };
        let observed_at = capture
            .as_ref()
            .map_or_else(current_unix_time, |(_, now)| *now);
        let log_dir = spec.log_dir.clone();
        let (result, retry_restriction) = super::watch_endpoint_retries(
            profile,
            &log_dir,
            stop_file.as_deref(),
            observed_at,
            |stop| finish_after_result(spec, stop, profile, field, signal_grace),
        )
        .await?;
        // GitHub #1235: the CLI printed its answer and was stopped only because it did not exit.
        let answered = result.stopped
            && fs::read_to_string(dir.join(RESULT_STOP)).is_ok_and(|reason| reason == "result");
        // A received answer is not a provider failure, whatever its own text says.
        let provider_failure = (!answered)
            .then(|| fallback::process_failure(profile, &result, observed_at, Stage::Coordinator))
            .flatten();
        if let Some(decision) = provider_failure
            .as_ref()
            .filter(|d| d.action == Action::Block)
        {
            return Err(decision.detail(&failure("coordinator", &result)));
        }
        if let Some((observed, _)) = capture.as_mut()
            && let Some(restriction) = retry_restriction.or_else(|| {
                provider_failure
                    .as_ref()
                    .filter(|d| d.kind != Kind::TransientCapacity)
                    .and_then(|d| d.restriction.clone())
            })
        {
            let unreachable = restriction.source == "unreachable";
            **observed = Some(restriction);
            if unreachable {
                return Err(crate::ui::messages::text("room.provider_unreachable").into());
            }
            return Err(failure("coordinator", &result));
        }
        attempts.valid_rewrite = first_rewrite
            && result.timed_out
            && read_profile_document(profile, &result.stdout, field).is_ok_and(|reply| {
                reply[field]
                    .as_str()
                    .is_some_and(|goal| !goal.trim().is_empty())
            });
        attempts.enough_time_for_retry = !goal_rewrite
            || (!result.timed_out
                && timeout.saturating_sub(began.elapsed()) > CAPACITY_RETRY_PAUSE);
        let outcome = if answered {
            read_profile_document(profile, &result.stdout, field)
        } else if result.exit_code != Some(0) || result.timed_out || result.stopped {
            Err(failure("coordinator", &result))
        } else {
            read_profile_document(profile, &result.stdout, field)
        };
        let Err(error) = outcome else { return outcome };
        let mut obs = Observation::text(Stage::Coordinator, &error, observed_at);
        obs.exit_code = result.exit_code;
        obs.stopped = result.stopped;
        obs.timed_out = result.timed_out;
        obs.invalid_reply = error.starts_with(document::NO_JSON);
        obs.attempts = attempts;
        let decision = policy.decide(&obs);
        match (decision.kind, decision.action) {
            (Kind::Timeout, Action::Retry) => {
                attempts.timeout_retried = true;
                fs::rename(dir.join("process"), dir.join("process-timeout-1"))
                    .map_err(|e| e.to_string())?;
                let instruction = "Previous attempt timed out. Answer now using only the supplied text. Do not use tools.";
                if let Some((task, format)) = prompt.rsplit_once("\n# Format\n") {
                    prompt = format!("{task}\n{instruction}\n\n# Format\n{format}");
                }
                fs::write(&task_file, &prompt).map_err(|e| e.to_string())?;
            }
            (Kind::TransientCapacity, Action::Retry) => {
                attempts.capacity += 1;
                fs::rename(
                    dir.join("process"),
                    dir.join(format!("process-capacity-{}", attempts.capacity)),
                )
                .map_err(|e| e.to_string())?;
                tokio::time::sleep(CAPACITY_RETRY_PAUSE).await;
            }
            (Kind::InvalidReply, Action::Retry) => {
                attempts.format_retried = true;
                prompt = crate::prompt_form::with_previous_reply(&prompt, &error);
                fs::rename(dir.join("process"), dir.join("process-format-1"))
                    .map_err(|e| e.to_string())?;
                fs::write(&task_file, &prompt).map_err(|e| e.to_string())?;
            }
            (Kind::TransientCapacity, Action::Fallback) => {
                if let Some((observed, _)) = capture.as_mut() {
                    **observed = decision.restriction;
                }
                return Err(error);
            }
            (_, Action::Block) => return Err(decision.detail(&error)),
            _ => return Err(error),
        }
    }
}

/// GitHub #1235: the attempt's own stop file; "result" means the answer arrived and the CLI did not exit.
const RESULT_STOP: &str = "result.stop";

/// Runs one attempt. Once stdout holds the profile's answer, the CLI gets `grace` to exit and is then stopped,
/// so an answer is never lost to the attempt timeout. The caller's stop file still stops it at once.
async fn finish_after_result(
    spec: ProcessSpec,
    stop: Option<PathBuf>,
    profile: &AgentProfile,
    field: &str,
    grace: Duration,
) -> Result<process::ProcessResult, String> {
    let dir = spec.log_dir.parent().ok_or("attempt logs need a parent")?;
    let own = dir.join(RESULT_STOP);
    let _ = fs::remove_file(&own);
    let stdout = spec.log_dir.join("stdout.jsonl");
    let watch = async {
        let mut seen = 0;
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            if stop.as_ref().is_some_and(|p| p.exists()) {
                let _ = fs::write(&own, "stop");
                return;
            }
            let size = fs::metadata(&stdout).map_or(0, |m| m.len());
            if size != seen {
                seen = size;
                if read_profile_document(profile, &stdout, field).is_ok() {
                    tokio::time::sleep(grace).await;
                    let _ = fs::write(&own, "result");
                    return;
                }
            }
        }
    };
    let run = process::run_until(spec, Some(own.clone()));
    tokio::pin!(run);
    tokio::select! {
        result = &mut run => result,
        () = watch => run.await,
    }
}

/// Pause before the coordinator retries a model that was at capacity.
const CAPACITY_RETRY_PAUSE: Duration = Duration::from_secs(30);

pub(crate) async fn run_read_only(
    chain: &mut Chain,
    run: super::JsonRun<'_>,
    mut on_selection: impl FnMut(&Selection) -> Result<(), String>,
    mut before_retry: impl FnMut(&Path) -> Result<(), String>,
) -> Result<(Selection, serde_json::Value), String> {
    let began = std::time::Instant::now();
    let mut attempt = 0;
    loop {
        let selected = chain.select()?;
        let dir = if attempt == 0 {
            run.dir.to_path_buf()
        } else {
            run.dir.join(format!("fallback-{attempt}"))
        };
        let timeout = run
            .timeout
            .checked_sub(began.elapsed())
            .ok_or("coordinator timed out")?;
        on_selection(&selected)?;
        let mut restriction = None;
        let result = super::run_json_attempt(
            &selected.profile,
            super::JsonRun {
                dir: &dir,
                stop_file: run.stop_file.clone(),
                timeout,
                ..run
            },
            Some((&mut restriction, chain.now())),
            false,
        )
        .await;
        match (result, restriction) {
            (Ok(value), _) => {
                before_retry(&dir)?;
                return Ok((selected, value));
            }
            (Err(error), Some(restriction)) => {
                chain.observe(&selected.profile, restriction)?;
                if chain.select().is_err() || run.stop_file.as_deref().is_some_and(Path::exists) {
                    return Err(error);
                }
                before_retry(&dir)?;
                attempt += 1;
            }
            (Err(error), None) => return Err(error),
        }
    }
}
