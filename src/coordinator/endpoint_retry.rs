//! Provider-neutral handling of explicit retry events and connection failures.
use crate::{
    agent_settings::RetryEvent,
    availability::{self, Restriction},
    plan::AgentProfile,
};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

const MAX_EVENT: usize = 1024 * 1024;
const CHUNK: usize = 64 * 1024;

fn sequence(profile: &AgentProfile) -> Option<RetrySequence> {
    let rule = crate::agent_settings::settings_for(profile.parser, profile.agent_settings.as_ref())
        .ok()??
        .retry_event?;
    Some(RetrySequence {
        rule,
        consecutive: 0,
    })
}

struct RetrySequence {
    rule: RetryEvent,
    consecutive: usize,
}

impl RetrySequence {
    fn observe(&mut self, event: &Value, now: i64) -> Option<Restriction> {
        if event["type"].as_str() != Some(&self.rule.event_type) {
            return None;
        }
        let error = event
            .pointer(&self.rule.error_pointer)
            .unwrap_or(&Value::Null);
        let found = availability::detect(error, &error.to_string(), now)
            .filter(|r| r.source == "unreachable");
        if found.is_some() {
            self.consecutive += 1;
        } else {
            self.consecutive = 0;
        }
        found.filter(|_| self.consecutive >= self.rule.consecutive.max(1))
    }
}

async fn monitor(
    mut retry: RetrySequence,
    log_dir: &Path,
    user_stop: Option<&Path>,
    stop_marker: &Path,
    now: i64,
) -> Option<Restriction> {
    let stdout = log_dir.join("stdout.jsonl");
    let started = Instant::now();
    let mut offset = 0;
    let mut pending = Vec::new();
    let mut discarding = false;
    let mut chunk = vec![0u8; CHUNK];
    let mut detected = None;
    loop {
        let stop = if user_stop.is_some_and(Path::exists) {
            Some("operator stop")
        } else {
            detected.as_ref().map(|_| "provider unreachable")
        };
        if let Some(reason) = stop
            && tokio::fs::write(stop_marker, reason.as_bytes())
                .await
                .is_ok()
        {
            return detected;
        }
        if detected.is_none()
            && let Ok(mut file) = tokio::fs::File::open(&stdout).await
            && file.seek(std::io::SeekFrom::Start(offset)).await.is_ok()
            && let Ok(n) = file.read(&mut chunk).await
        {
            offset += n as u64;
            for part in chunk[..n].split_inclusive(|b| *b == b'\n') {
                if !discarding && pending.len() + part.len() <= MAX_EVENT {
                    pending.extend_from_slice(part);
                } else {
                    discarding = true;
                }
                if part.ends_with(b"\n") {
                    if !discarding && let Ok(event) = serde_json::from_slice(&pending) {
                        detected = retry.observe(&event, now + started.elapsed().as_secs() as i64);
                    } else {
                        retry.consecutive = 0;
                    }
                    pending.clear();
                    discarding = false;
                    if detected.is_some() {
                        break;
                    }
                }
            }
            if detected.is_some() {
                continue;
            }
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

pub(crate) async fn watch_endpoint_retries<T, F, Fut>(
    profile: &AgentProfile,
    log_dir: &Path,
    user_stop: Option<&Path>,
    now: i64,
    run: F,
) -> Result<(T, Option<Restriction>), String>
where
    F: FnOnce(Option<PathBuf>) -> Fut,
    Fut: std::future::Future<Output = Result<T, String>>,
{
    let Some(rule) = sequence(profile).filter(|_| !user_stop.is_some_and(Path::exists)) else {
        return run(user_stop.map(Path::to_path_buf))
            .await
            .map(|result| (result, None));
    };
    let stop_marker = log_dir.join("provider-unreachable.stop");
    let mut work = Box::pin(run(Some(stop_marker.clone())));
    let mut watcher = Box::pin(monitor(rule, log_dir, user_stop, &stop_marker, now));
    let (result, reason) = tokio::select! {
        biased;
        result = &mut work => (result?, None),
        reason = &mut watcher => (work.await?, reason),
    };
    Ok((
        result,
        reason.filter(|_| !user_stop.is_some_and(Path::exists)),
    ))
}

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
    let mut retry = sequence(profile);
    let mut restriction = None;
    let mut retry_restriction = None;
    for line in stdout.lines() {
        if let Some(retry) = retry.as_mut()
            && let Ok(raw) = serde_json::from_str(line)
        {
            retry_restriction = retry.observe(&raw, now).or(retry_restriction);
        }
        let mut decoder = crate::protocol::Decoder::for_profile(profile, 128 * 1024);
        let Ok(events) = decoder.push(format!("{line}\n").as_bytes()) else {
            continue;
        };
        for event in events {
            if event.kind == crate::protocol::EventKind::Denied || event.payload["denied"] == true {
                return None;
            }
            if event.kind == crate::protocol::EventKind::Error {
                restriction = availability::detect(&event.payload, &event.payload.to_string(), now)
                    .or(restriction);
            }
        }
    }
    restriction.or_else(|| {
        if result.exit_code == Some(0) {
            return None;
        }
        retry_restriction
            .or_else(|| availability::detect(&Value::Null, &stderr, now))
            .or_else(|| {
                if profile.parser != crate::protocol::Provider::Custom {
                    return None;
                }
                stdout
                    .lines()
                    .rev()
                    .filter(|line| serde_json::from_str::<Value>(line).is_err())
                    .find_map(|line| {
                        availability::detect(&Value::Null, line, now)
                            .filter(|r| r.source == "unreachable")
                    })
            })
    })
}

#[cfg(test)]
#[path = "../../tests/unit/endpoint_retry.rs"]
mod tests;
