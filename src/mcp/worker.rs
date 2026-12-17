//! GitHub #1345: phase/task workers start without MCP servers unless the task needs them. App imports already
//! reach workers as prompt text, so a task needs MCP only when it names MCP or a configured server: an app MCP
//! server, goal source or tool (startup.json), its host, or a server in the CLI's own config.
use crate::{agent_settings::NoMcp, plan::AgentProfile};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

const GENERIC: &[&str] = &[
    "mcp", "server", "servers", "local", "remote", "api", "http", "https", "www", "com", "net",
    "org", "app", "the", "and", "tool", "tools", "read", "get", "search",
];

/// Adds what makes the CLI skip MCP; returns false when the task needs MCP or the agent has no switch.
pub fn worker_off(
    profile: &AgentProfile,
    prompt: &str,
    workspace: &Path,
    cwd: &Path,
    args: &mut Vec<String>,
    env: &mut BTreeMap<String, String>,
) -> Result<bool, String> {
    let settings =
        crate::agent_settings::settings_for(profile.parser, profile.agent_settings.as_ref())?;
    let Some(off) = settings.and_then(|s| s.invocation.no_mcp) else {
        return Ok(false);
    };
    let home = profile
        .environment
        .get("HOME")
        .cloned()
        .or_else(|| std::env::var("HOME").ok())
        .or_else(|| std::env::var("USERPROFILE").ok());
    let servers = configured(&off, home.as_deref(), cwd);
    if needs(prompt, &keywords(workspace, &servers)) {
        return Ok(false);
    }
    args.extend(off.args.iter().cloned());
    // shortcut: a server name outside [A-Za-z0-9_-] stays enabled; quote it per CLI if such names show up.
    let names: Vec<_> = servers
        .iter()
        .filter(|s| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .collect();
    for name in &names {
        args.extend(off.server_args.iter().map(|a| a.replace("{server}", name)));
    }
    if let Some(var) = off.server_env.as_ref().filter(|_| !names.is_empty()) {
        let current = env
            .get(&var.name)
            .cloned()
            .or_else(|| std::env::var(&var.name).ok());
        let mut value = current
            .and_then(|v| serde_json::from_str::<Value>(&v).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        for name in &names {
            let mut node = &mut value;
            let pointer = var.pointer.replace("{server}", name);
            let mut parts = pointer.split('/').skip(1).peekable();
            while let Some(part) = parts.next() {
                if !node.is_object() {
                    *node = json!({});
                }
                let slot = node
                    .as_object_mut()
                    .unwrap()
                    .entry(part)
                    .or_insert(Value::Null);
                if parts.peek().is_none() {
                    *slot = Value::Bool(false);
                }
                node = slot;
            }
        }
        env.insert(var.name.clone(), value.to_string());
    }
    Ok(true)
}

fn configured(off: &NoMcp, home: Option<&str>, cwd: &Path) -> Vec<String> {
    let mut names = Vec::new();
    for list in &off.servers {
        let Some(path) = (match home {
            Some(home) => Some(list.path.replace("{home}", home)),
            None => (!list.path.contains("{home}")).then(|| list.path.clone()),
        }) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(path.replace("{cwd}", &cwd.to_string_lossy()))
        else {
            continue;
        };
        if path.ends_with(".toml") {
            // shortcut: reads `[key.name]` tables only, not an inline `key = {..}` table.
            let prefix = format!("[{}.", list.key);
            for rest in text
                .lines()
                .filter_map(|l| l.trim().strip_prefix(prefix.as_str()))
            {
                let name = match rest.strip_prefix('"') {
                    Some(quoted) => quoted.split('"').next(),
                    None => rest.split(['.', ']']).next(),
                };
                names.extend(name.map(str::to_string));
            }
        } else if let Ok(value) = super::jsonc::parse(&text)
            && let Some(map) = value.get(&list.key).and_then(Value::as_object)
        {
            names.extend(map.keys().cloned());
        }
    }
    names.sort();
    names.dedup();
    names
}

fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
}

fn keywords(workspace: &Path, servers: &[String]) -> Vec<String> {
    let mut names: Vec<String> = servers.to_vec();
    if let Ok(text) = std::fs::read_to_string(workspace.join("startup.json"))
        && let Ok(saved) = serde_json::from_str::<Value>(&text)
    {
        let config = &saved["config"];
        for (name, server) in config["mcp"].as_object().into_iter().flatten() {
            names.push(name.clone());
            if let Some(host) = server["url"]
                .as_str()
                .and_then(|u| u.split("://").nth(1))
                .and_then(|r| r.split(['/', ':']).next())
            {
                names.push(host.to_string());
            }
        }
        for (name, binding) in config["goal_sources"].as_object().into_iter().flatten() {
            names.push(name.clone());
            names.extend(
                ["server", "tool"]
                    .iter()
                    .filter_map(|k| binding[*k].as_str().map(str::to_string)),
            );
        }
    }
    let mut out: Vec<String> = names
        .iter()
        .flat_map(|n| words(n).collect::<Vec<_>>())
        .filter(|w| w.chars().count() >= 3 && !GENERIC.contains(&w.as_str()))
        .collect();
    out.sort();
    out.dedup();
    out
}

fn needs(prompt: &str, keywords: &[String]) -> bool {
    words(prompt).any(|w| w == "mcp" || keywords.contains(&w))
}
