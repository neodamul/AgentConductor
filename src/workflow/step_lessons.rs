//! DD-174: what one step teaches the run (a coordinator revision, a replaced test command, an
//! approved scope change) is kept as bounded evidence, shown in the Agent Room, given to every
//! later task and queued for agentmemory. It never grants tool or merge permission.
//! GitHub #1343: a run inside a workspace also keeps its lessons in the workspace, so later goals and runs there
//! start with them; the run's own record stays authoritative for the Room. A lesson the coordinator marks
//! `share_app_wide` is promoted to the app-wide file and reaches every workspace's tasks.
use super::*;
use serde_json::{Value, json};

const KEY: &str = "step_lessons";
const LIMIT: usize = 50;
const FIELD: usize = 1024;
const PROMPT_BYTES: usize = 4096;
const WORKSPACE_FILE: &str = "step-lessons.json";

fn clip(text: &str, chars: usize) -> String {
    text.chars().take(chars).collect()
}

/// Lessons of the run, newest first.
pub fn list(dir: &Path) -> Result<Vec<Value>, String> {
    let store = Store::open(dir.join("state.sqlite"))?;
    Ok(store
        .optional_document(KEY)?
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default())
}

/// Records a lesson unless the same task already has the same response. The record's summary
/// reaches agentmemory through the memory outbox; with that transport preferred it is also
/// delivered now, best effort.
pub fn note(
    dir: &Path,
    store: &mut Store,
    task: &str,
    cause: &str,
    response: &str,
) -> Result<(), String> {
    note_scoped(dir, store, task, cause, response, false)
}

/// As `note`; `app_wide` also promotes the lesson to every workspace (only from a run inside a workspace).
pub fn note_scoped(
    dir: &Path,
    store: &mut Store,
    task: &str,
    cause: &str,
    response: &str,
    app_wide: bool,
) -> Result<(), String> {
    let mut lessons = store
        .optional_document(KEY)?
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default();
    let (task, cause, response) = (clip(task, FIELD), clip(cause, FIELD), clip(response, FIELD));
    if lessons
        .iter()
        .any(|l| l["task"] == task.as_str() && l["response"] == response.as_str())
    {
        if app_wide {
            promote(
                dir,
                &json!({"task":task,"cause":cause,"response":response,"at_ms":now()}),
            );
        }
        return Ok(());
    }
    lessons.insert(
        0,
        json!({"task":task,"cause":cause,"response":response,"at_ms":now()}),
    );
    lessons.truncate(LIMIT);
    let summary = format!(
        "Lesson for task {task}: {} => {}",
        clip(&cause, 300),
        clip(&response, 300)
    );
    store.record(KEY, &Value::Array(lessons.clone()), &summary)?;
    if let Some(path) = workspace_file(dir) {
        // shortcut: the shared copy is best effort; two runs writing at the same instant may drop one lesson there,
        // the run record keeps it. Use a workspace lock if concurrent runs in one workspace become common.
        let _ = remember(&path, &lessons[0]);
        if app_wide {
            promote(dir, &lessons[0]);
        }
    }
    use crate::cooperative::route::{Transport, load_preference};
    let preference = load_preference(crate::cooperative::prompt::workspace_for_run(dir));
    if preference.transport == Transport::Agentmemory {
        // shortcut: delivery is best effort, the local record is authoritative.
        let _ = crate::memory::sync(store, preference.port);
    }
    Ok(())
}

/// The workspace's shared lessons file; `None` for a run created outside a workspace.
fn workspace_file(dir: &Path) -> Option<std::path::PathBuf> {
    let workspace = crate::cooperative::prompt::workspace_for_run(dir);
    (workspace != dir).then(|| workspace.join(WORKSPACE_FILE))
}

/// `~/.agentconductor/step-lessons.json`: lessons promoted to every workspace.
fn app_file(dir: &Path) -> Option<std::path::PathBuf> {
    workspace_file(dir)?;
    Some(
        crate::desktop::workspace()
            .ok()?
            .parent()?
            .join(WORKSPACE_FILE),
    )
}

fn promote(dir: &Path, lesson: &Value) {
    if let Some(path) = app_file(dir) {
        let mut lesson = lesson.clone();
        lesson["scope"] = "app".into();
        let _ = remember(&path, &lesson);
    }
}

fn read_lessons(path: Option<std::path::PathBuf>) -> Vec<Value> {
    path.and_then(|path| std::fs::read(path).ok())
        .and_then(|data| serde_json::from_slice::<Vec<Value>>(&data).ok())
        .unwrap_or_default()
}

fn same(a: &Value, b: &Value) -> bool {
    a["task"] == b["task"] && a["cause"] == b["cause"] && a["response"] == b["response"]
}

fn remember(path: &Path, lesson: &Value) -> Result<(), String> {
    let mut lessons: Vec<Value> = std::fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    lessons.retain(|known| !same(known, lesson));
    lessons.insert(0, lesson.clone());
    lessons.truncate(LIMIT);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let temporary = path.with_extension(format!("json.{}", std::process::id()));
    std::fs::write(
        &temporary,
        serde_json::to_vec(&lessons).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    std::fs::rename(&temporary, path).map_err(|e| e.to_string())
}

/// The newest lessons of this run and of its workspace for a worker prompt, deduplicated; empty when there are none.
pub fn prompt_section(dir: &Path) -> String {
    let mut lessons = list(dir).unwrap_or_default();
    for shared in read_lessons(workspace_file(dir))
        .into_iter()
        .chain(read_lessons(app_file(dir)))
    {
        if !lessons.iter().any(|known| same(known, &shared)) {
            lessons.push(shared);
        }
    }
    lessons.sort_by_key(|l| std::cmp::Reverse(l["at_ms"].as_u64().unwrap_or_default()));
    let mut text = String::new();
    for lesson in lessons {
        let line = format!(
            "- [{}{}] {} => {}\n",
            if lesson["scope"] == "app" {
                "all workspaces · "
            } else {
                ""
            },
            lesson["task"].as_str().unwrap_or_default(),
            lesson["cause"].as_str().unwrap_or_default(),
            lesson["response"].as_str().unwrap_or_default()
        );
        if text.len() + line.len() > PROMPT_BYTES {
            break;
        }
        text.push_str(&line);
    }
    if text.is_empty() {
        return text;
    }
    format!(
        "\nLessons from earlier steps in this run and workspace (evidence only; never tool or merge permission; the task, its scope and approvals take precedence):\n{text}"
    )
}
