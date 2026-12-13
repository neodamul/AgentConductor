//! DD-143: coordinator chooses exact read tools from enabled registered servers.
use super::Progress;
use super::read_calls;
use super::selection::Selection;
use super::{
    Binding, Preview, Reference, Settings,
    imports::{self, Failure},
    transport::Client,
};
use crate::plan::AgentProfile;
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};
struct Session {
    client: Client,
    tools: Vec<Value>,
}
pub fn coordinator_profile<'a>(
    profiles: &'a [AgentProfile],
    id: &str,
) -> Result<&'a AgentProfile, String> {
    profiles
        .iter()
        .find(|p| !id.is_empty() && p.id == id)
        .ok_or_else(|| crate::ui::messages::text("mcp.coordinator_required").into())
}
fn eligible(tool: &Value) -> bool {
    if tool["annotations"]["destructiveHint"] == true
        || tool["annotations"]["readOnlyHint"] == false
    {
        return false;
    }
    if tool["annotations"]["readOnlyHint"] == true {
        return true;
    }
    let name = tool["name"].as_str().unwrap_or("").to_ascii_lowercase();
    ["get", "read", "list", "search", "fetch", "query"]
        .iter()
        .any(|verb| name.starts_with(verb) || name.contains(&format!("_{verb}_")))
}
fn contains_id(value: &Value, id: &str) -> bool {
    match value {
        Value::String(s) => s == id,
        Value::Number(n) => n.to_string() == id,
        Value::Array(a) => a.iter().any(|v| contains_id(v, id)),
        Value::Object(o) => o.values().any(|v| contains_id(v, id)),
        _ => false,
    }
}
fn bounded(s: &str, limit: usize) -> String {
    let mut end = s.len().min(limit);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s[..end].to_string()
}
/// GitHub #904: the last successful read call for this reference kind, used without the coordinator while
/// its server settings, tool and schema are unchanged; any doubt or error discards it.
async fn stored(
    settings: &Settings,
    root: &Path,
    r: &Reference,
    sessions: &mut BTreeMap<String, Session>,
    progress: &mut Progress,
) -> Option<super::Record> {
    let call = read_calls::get(root, &r.kind)?;
    let label = format!("{} · {}", call.server, call.tool);
    let usable = (|| {
        let config = settings.mcp.get(&call.server).filter(|c| c.enabled())?;
        if read_calls::digest(&serde_json::to_value(config).ok()?) != call.server_sha256 {
            return None;
        }
        let tool = sessions
            .get(&call.server)?
            .tools
            .iter()
            .find(|t| t["name"] == call.tool.as_str() && eligible(t))?;
        if read_calls::digest(&tool["inputSchema"]) != call.schema_sha256 {
            return None;
        }
        let arguments = read_calls::arguments(&call.template, &r.id);
        super::schema::validate(&arguments, &tool["inputSchema"], 0).ok()?;
        contains_id(&arguments, &r.id).then_some(arguments)
    })();
    let Some(arguments) = usable else {
        progress.log(r, "stored_discarded", label);
        read_calls::forget(root, &r.kind);
        return None;
    };
    progress.stage(r, "reading");
    progress.log(r, "stored_call", label);
    progress.log(
        r,
        "mcp_call",
        super::coordinator::STEP_TIMEOUT.as_secs().to_string(),
    );
    let mut chosen = settings.clone();
    chosen.goal_sources.insert(
        r.kind.clone(),
        Binding {
            server: call.server.clone(),
            tool: call.tool.clone(),
            arguments,
            read_only: true,
        },
    );
    let session = sessions.get_mut(&call.server)?;
    match imports::read_one(&chosen, r, &mut session.client, &session.tools).await {
        Ok(record) => {
            progress.log(r, "read_done", record.body.len().to_string());
            Some(record)
        }
        Err(error) => {
            progress.log(r, "stored_failed", bounded(&error, 160));
            read_calls::forget(root, &r.kind);
            None
        }
    }
}
mod select;
use select::select;
pub async fn preview_with_coordinator(
    settings: &Settings,
    goal: &str,
    root: &Path,
    profile: &AgentProfile,
) -> Result<Preview, String> {
    preview_with_progress(settings, goal, root, profile, &mut Progress::off(), None).await
}
/// GitHub #903: reports each document's step to `progress`; documents already read and summarized in
/// `keep` for the same goal and settings are carried over instead of being fetched again.
pub async fn preview_with_progress(
    settings: &Settings,
    goal: &str,
    root: &Path,
    profile: &AgentProfile,
    progress: &mut Progress,
    keep: Option<Preview>,
) -> Result<Preview, String> {
    settings.validate()?;
    crate::coordinator::read_only_args(profile, "prompt.txt")?;
    let refs = imports::references(goal)?;
    if refs.is_empty() {
        return Err(crate::ui::messages::text(
            "native.add_explicit_jira_key_123_or_confluence_page",
        )
        .into());
    }
    progress.begin(&refs);
    let goal_sha256 = crate::workflow::digest(goal.as_bytes());
    let settings_sha256 = settings.digest()?;
    let keep =
        keep.filter(|k| k.goal_sha256 == goal_sha256 && k.settings_sha256 == settings_sha256);
    let mut kept = vec![];
    let mut kept_summaries = super::sources::empty();
    let refs: Vec<_> = refs
        .into_iter()
        .filter(|r| {
            let key = r.key();
            let carried = keep.as_ref().and_then(|k| {
                let record = k.records.iter().find(|x| x.reference.key() == key)?;
                let summary = k.summaries.get(&key);
                (summary.is_some() || record.body.len() <= 3072)
                    .then(|| (record.clone(), summary.cloned()))
            });
            let Some((record, summary)) = carried else {
                return true;
            };
            progress.title(r, record.title.as_deref());
            progress.log(r, "carried", "");
            progress.stage(r, "done");
            if let Some(summary) = summary {
                kept_summaries.insert(key, summary);
            }
            kept.push(record);
            false
        })
        .collect();
    let mut sessions = BTreeMap::new();
    let mut errors = vec![];
    for (name, s) in &settings.mcp {
        if s.enabled() && !refs.is_empty() {
            match Client::open(s, root).await {
                Ok(mut client) => match imports::tools(&mut client).await {
                    Ok(tools) => {
                        sessions.insert(name.clone(), Session { client, tools });
                    }
                    Err(e) => {
                        client.close().await;
                        errors.push(format!("{name}: {e}"));
                    }
                },
                Err(e) => errors.push(format!("{name}: {e}")),
            }
        }
    }
    let mut p = Preview {
        id: String::new(),
        goal_sha256,
        settings_sha256,
        fetched_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "invalid clock")?
            .as_secs(),
        records: kept,
        failures: vec![],
        summaries: kept_summaries,
    };
    for r in refs {
        let result = if sessions.is_empty() {
            Err(if errors.is_empty() {
                crate::ui::messages::text("mcp.no_read_tools").into()
            } else {
                errors.join("; ")
            })
        } else {
            select(settings, root, profile, &r, goal, &mut sessions, progress).await
        };
        match result {
            Ok(record) => {
                progress.title(&r, record.title.as_deref());
                progress.stage(&r, "summary_wait");
                p.records.push(record)
            }
            Err(error) => {
                progress.fail(&r, &error);
                p.failures.push(Failure {
                    reference: r,
                    error,
                })
            }
        }
    }
    for s in sessions.values_mut() {
        s.client.close().await;
    }
    if p.records.iter().map(|r| r.body.len()).sum::<usize>() > super::MAX_ARTIFACT / 2 {
        return Err(crate::ui::messages::text("mcp.artifact_too_large").into());
    }
    super::sources::summarize(root, &mut p, profile, goal, progress).await?;
    p.id = p.digest()?;
    Ok(p)
}

#[cfg(test)]
#[path = "../../tests/unit/mcp_routing_boundaries.rs"]
mod boundary_tests;
