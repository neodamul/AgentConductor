use super::fallback::{Chain, Selection};
use super::*;
use crate::availability::Restriction;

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
        let result = process::run_until(
            ProcessSpec {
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
            },
            stop_file.clone(),
        )
        .await?;
        if let Some((observed, now)) = capture.as_mut()
            && let Some(restriction) = fallback::process_restriction(profile, &result, *now)
            && restriction.source != "transient_capacity"
        {
            **observed = Some(restriction);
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

/// Pause before the coordinator asks a model that was at capacity again.
const CAPACITY_RETRY_PAUSE: Duration = Duration::from_secs(30);

/// Only failures emitted by the CLI can change routing; prompt/reply prose cannot.
pub(crate) fn process_restriction(
    profile: &AgentProfile,
    result: &crate::process::ProcessResult,
    now: i64,
) -> Option<Restriction> {
    if result.stopped || result.timed_out {
        return None;
    }
    let stderr = super::log_tail(&result.stderr, 32 * 1024);
    if crate::protocol::claude_permissions::is_policy_error(&stderr) {
        return None;
    }
    let stdout = super::log_tail(&result.stdout, 64 * 1024);
    let mut restriction = None;
    for line in stdout.lines() {
        let mut decoder = crate::protocol::Decoder::for_profile(profile, 128 * 1024);
        let Ok(events) = decoder.push(format!("{line}\n").as_bytes()) else {
            continue;
        };
        for event in events {
            if event.kind == crate::protocol::EventKind::Denied || event.payload["denied"] == true {
                return None;
            }
            if event.kind == crate::protocol::EventKind::Error {
                let text = event.payload.to_string();
                restriction =
                    crate::availability::detect(&event.payload, &text, now).or(restriction);
            }
        }
    }
    restriction.or_else(|| {
        (result.exit_code != Some(0))
            .then(|| crate::availability::detect(&serde_json::Value::Null, &stderr, now))
            .flatten()
    })
}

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
