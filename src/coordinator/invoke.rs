use super::fallback::{Chain, Selection};
use super::*;
use crate::availability::Restriction;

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
    let mut asked_again = false;
    let mut timeout_retried = false;
    let began = std::time::Instant::now();
    let signal_grace = if goal_rewrite {
        timeout.min(Duration::from_secs(20)) / 20
    } else {
        Duration::from_secs(5)
    };
    // A model "at capacity" is momentary (user decision 2026-10-14): ask again after a short
    // pause, at most three times, keeping each earlier attempt's logs.
    let mut retries = 0;
    loop {
        let first_rewrite = goal_rewrite && !timeout_retried && !asked_again && retries == 0;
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
            .map_or_else(|| current_unix_time(), |(_, now)| *now);
        let log_dir = spec.log_dir.clone();
        let (result, retry_restriction) = super::watch_endpoint_retries(
            profile,
            &log_dir,
            stop_file.as_deref(),
            observed_at,
            |stop| process::run_until(spec, stop),
        )
        .await?;
        if let Some((observed, now)) = capture.as_mut()
            && let Some(restriction) =
                retry_restriction.or_else(|| fallback::process_restriction(profile, &result, *now))
            && restriction.source != "transient_capacity"
        {
            let unreachable = restriction.source == "unreachable";
            **observed = Some(restriction);
            if unreachable {
                return Err(crate::ui::messages::text("room.provider_unreachable").into());
            }
            return Err(failure("coordinator", &result));
        }
        if first_rewrite
            && result.timed_out
            && !result.stopped
            && !read_profile_document(profile, &result.stdout, field).is_ok_and(|reply| {
                reply[field]
                    .as_str()
                    .is_some_and(|goal| !goal.trim().is_empty())
            })
        {
            timeout_retried = true;
            fs::rename(dir.join("process"), dir.join("process-timeout-1"))
                .map_err(|e| e.to_string())?;
            let instruction = "Previous attempt timed out. Answer now using only the supplied text. Do not use tools.";
            if let Some((task, format)) = prompt.rsplit_once("\n# Format\n") {
                prompt = format!("{task}\n{instruction}\n\n# Format\n{format}");
            }
            fs::write(&task_file, &prompt).map_err(|e| e.to_string())?;
            continue;
        }
        let outcome = if result.exit_code != Some(0) || result.timed_out || result.stopped {
            Err(failure("coordinator", &result))
        } else {
            read_profile_document(profile, &result.stdout, field)
        };
        match outcome {
            Err(error)
                if !timeout_retried
                    && retries < 3
                    && !result.stopped
                    && (!goal_rewrite
                        || (!result.timed_out
                            && timeout.saturating_sub(began.elapsed()) > CAPACITY_RETRY_PAUSE))
                    && crate::availability::transient_capacity(&error) =>
            {
                retries += 1;
                fs::rename(
                    dir.join("process"),
                    dir.join(format!("process-capacity-{retries}")),
                )
                .map_err(|e| e.to_string())?;
                tokio::time::sleep(CAPACITY_RETRY_PAUSE).await;
            }
            // GitHub #235: a reply that is not the requested JSON is asked for once more, with the reason.
            Err(error)
                if !timeout_retried
                    && !asked_again
                    && result.exit_code == Some(0)
                    && !result.stopped
                    && error.starts_with(document::NO_JSON) =>
            {
                asked_again = true;
                prompt = crate::prompt_form::with_previous_reply(&prompt, &error);
                fs::rename(dir.join("process"), dir.join("process-format-1"))
                    .map_err(|e| e.to_string())?;
                fs::write(&task_file, &prompt).map_err(|e| e.to_string())?;
            }
            outcome => return outcome,
        }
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
