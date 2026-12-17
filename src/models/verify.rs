//! GitHub #1340: a custom CLI's hand-typed model IDs are offered only after one minimal probe run accepts them.
use super::*;
use crate::plan::{CatalogOrigin, ModelCheck};
use crate::protocol::{Decoder, EventKind};

/// Explicit verification also checks IDs with a cached success for this executable.
pub async fn manual(
    profile: &AgentProfile,
    dir: &Path,
    recheck: bool,
) -> Result<ModelCatalog, String> {
    validate_probe_timeout(
        profile
            .model_probe_timeout_seconds
            .unwrap_or(DEFAULT_PROBE_TIMEOUT_SECONDS),
    )?;
    let mut catalog = profile
        .catalog
        .clone()
        .filter(|c| c.origin == CatalogOrigin::Manual && !c.models.is_empty())
        .ok_or("custom catalog discovery is not configured")?;
    catalog
        .checks
        .retain(|model, _| catalog.models.contains(model));
    for (index, model) in catalog.models.clone().iter().enumerate() {
        if !recheck
            && catalog
                .checks
                .get(model)
                .is_some_and(|c| current(c, profile))
        {
            continue;
        }
        let outcome = probe(
            profile,
            &catalog,
            model,
            &dir.join(format!("probe-{index}")),
        )
        .await;
        catalog.checks.insert(
            model.clone(),
            ModelCheck {
                verified: outcome.is_ok(),
                reason: outcome.err().unwrap_or_default(),
                executable: profile.executable.clone(),
                checked_at: timestamp(),
            },
        );
    }
    Ok(catalog)
}

pub fn current(check: &ModelCheck, profile: &AgentProfile) -> bool {
    check.verified && check.executable == profile.executable
}

async fn probe(
    profile: &AgentProfile,
    catalog: &ModelCatalog,
    model: &str,
    dir: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let task = dir.join("probe.md");
    std::fs::write(&task, "hi\n").map_err(|e| e.to_string())?;
    // The probe itself is what runs the unverified ID, so its argv is built as for a listed model.
    let mut subject = profile.clone();
    subject.catalog = Some(ModelCatalog {
        origin: CatalogOrigin::Discovered,
        ..catalog.clone()
    });
    let args = crate::adapters::session_args(&subject, Some(model), None, &task.to_string_lossy())?;
    let result = crate::process::run(crate::process::ProcessSpec {
        executable: crate::executable::resolve(&profile.executable)
            .unwrap_or_else(|| profile.executable.clone().into()),
        args,
        cwd: dir.to_path_buf(),
        input: if profile.input_mode == crate::adapters::InputMode::Stdin {
            b"hi\n".to_vec()
        } else {
            vec![]
        },
        log_dir: dir.join("log"),
        timeout: Duration::from_secs(u64::from(probe_timeout(profile))),
        signal_grace: Duration::from_secs(1),
        environment: profile.environment.clone(),
    })
    .await?;
    let stdout = std::fs::read(&result.stdout).unwrap_or_default();
    let stderr = std::fs::read(&result.stderr).unwrap_or_default();
    judge(
        profile,
        model,
        &stdout,
        &stderr,
        result.exit_code,
        result.timed_out,
    )
}

/// Exit code alone is not trusted: some CLIs warn about an unsupported model, print an error event and exit 0.
pub fn judge(
    profile: &AgentProfile,
    model: &str,
    stdout: &[u8],
    stderr: &[u8],
    exit_code: Option<i32>,
    timed_out: bool,
) -> Result<(), String> {
    if timed_out {
        return Err(format!(
            "the probe timed out after {} s",
            probe_timeout(profile)
        ));
    }
    let mut decoder = Decoder::for_profile(profile, 1024 * 1024);
    let mut bytes = stdout.to_vec();
    if !bytes.is_empty() && !bytes.ends_with(b"\n") {
        bytes.push(b'\n');
    }
    let events = decoder.push(&bytes)?;
    if let Some(error) = events
        .iter()
        .find(|e| matches!(e.kind, EventKind::Error | EventKind::Denied))
    {
        return Err(message(&error.payload));
    }
    let rejection = String::from_utf8_lossy(stdout).into_owned() + &String::from_utf8_lossy(stderr);
    if let Some(line) = rejection.lines().find(|line| rejects(line, model)) {
        return Err(line.trim().chars().take(300).collect());
    }
    if events.iter().any(|e| e.kind == EventKind::Result) && exit_code == Some(0) {
        return Ok(());
    }
    let tail: String = String::from_utf8_lossy(stderr)
        .trim()
        .chars()
        .take(300)
        .collect();
    Err(if exit_code == Some(0) {
        "the CLI returned no result event".into()
    } else if tail.is_empty() {
        format!("the CLI exited with {exit_code:?}")
    } else {
        tail
    })
}

fn probe_timeout(profile: &AgentProfile) -> u16 {
    profile
        .model_probe_timeout_seconds
        .unwrap_or(DEFAULT_PROBE_TIMEOUT_SECONDS)
}

fn rejects(line: &str, model: &str) -> bool {
    let lower = line.to_lowercase();
    lower.contains(&model.to_lowercase())
        && [
            "invalid",
            "unknown",
            "not found",
            "unsupported",
            "not supported",
            "not available",
            "does not exist",
            "error",
        ]
        .iter()
        .any(|word| lower.contains(word))
}

fn message(payload: &Value) -> String {
    let text = ["message", "error", "text"]
        .iter()
        .find_map(|key| payload.get(*key).and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_else(|| payload.to_string());
    text.chars().take(300).collect()
}
