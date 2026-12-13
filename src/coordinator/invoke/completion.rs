use super::*;
/// GitHub #1235: the attempt's own stop file; "result" means the answer arrived and the CLI did not exit.
pub(super) const RESULT_STOP: &str = "result.stop";

/// Runs one attempt. Once stdout holds the profile's answer, the CLI gets `grace` to exit and is then stopped,
/// so an answer is never lost to the attempt timeout. The caller's stop file still stops it at once.
pub(super) async fn finish_after_result(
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

pub(crate) async fn run_read_only(
    chain: &mut Chain,
    run: super::super::JsonRun<'_>,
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
        let result = super::super::run_json_attempt(
            &selected.profile,
            super::super::JsonRun {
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
