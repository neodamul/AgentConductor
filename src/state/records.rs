use super::Store;
use rusqlite::{OptionalExtension, TransactionBehavior, params};

impl Store {
    pub fn append_task_events(
        &mut self,
        task: &str,
        attempt: u64,
        events: &[crate::protocol::Event],
    ) -> Result<(), String> {
        if task.is_empty() || task.len() > 256 || attempt == 0 {
            return Err("invalid task event identity".into());
        }
        let attempt = i64::try_from(attempt).map_err(|_| "attempt overflow")?;
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let activity_key = format!("task_activity/{task}/{attempt}");
        let mut tool: serde_json::Value = tx
            .query_row(
                "SELECT value FROM documents WHERE key=?1",
                params![activity_key],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok())
            .map_or(serde_json::Value::Null, |v| v["tool"].clone());
        let mut last = None;
        for event in events {
            let seq = i64::try_from(event.seq).map_err(|_| "sequence overflow")?;
            let value = serde_json::to_string(event).map_err(|e| e.to_string())?;
            let prior: Option<String> = tx
                .query_row(
                    "SELECT value FROM task_events WHERE task=?1 AND attempt=?2 AND seq=?3",
                    params![task, attempt, seq],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            match prior {
                Some(prior) if prior != value => {
                    return Err("normalized task evidence changed".into());
                }
                Some(_) => {}
                None => {
                    tx.execute(
                        "INSERT INTO task_events VALUES(?1,?2,?3,?4)",
                        params![task, attempt, seq, value],
                    )
                    .map_err(|e| e.to_string())?;
                    // GitHub #732: when the event was read, kept beside the normalized evidence so replays still compare equal.
                    let read_ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_err(|e| e.to_string())?
                        .as_millis() as i64;
                    tx.execute(
                        "INSERT OR IGNORE INTO task_event_times VALUES(?1,?2,?3,?4)",
                        params![task, attempt, seq, read_ms],
                    )
                    .map_err(|e| e.to_string())?;
                    last = Some(event);
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_err(|e| e.to_string())?
                        .as_millis() as u64;
                    match crate::activity::tool_change(&event.payload) {
                        crate::activity::Change::Start(name) => {
                            tool = serde_json::json!({"name": name, "since_ms": now});
                        }
                        crate::activity::Change::End => tool = serde_json::Value::Null,
                        crate::activity::Change::None => {}
                    }
                }
            }
        }
        if let Some(event) = last {
            let observed_at_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_millis();
            tx.execute("INSERT INTO documents VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                params![format!("task_activity/{task}/{attempt}"),serde_json::to_string(&serde_json::json!({"seq":event.seq,"kind":event.kind,"observed_at_ms":observed_at_ms,"tool":tool})).map_err(|e|e.to_string())?])
                .map_err(|e|e.to_string())?;
            record_transaction(
                &tx,
                "intermediate",
                &serde_json::json!({"task":task,"attempt":attempt,"seq":event.seq,"kind":event.kind}),
                &format!(
                    "Task {task}, attempt {attempt}: intermediate {:?} report at sequence {}",
                    event.kind, event.seq
                ),
            )?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    /// The newest `limit` audit records with their summaries, oldest first, without the
    /// per-event progress records of agents.
    pub fn history(&self, limit: usize) -> Result<Vec<serde_json::Value>, String> {
        let mut query = self
            .0
            .prepare(
                "SELECT a.seq,a.event,a.payload,COALESCE(m.content,''),t.at FROM audit a LEFT JOIN audit_times t ON t.seq=a.seq \
                 LEFT JOIN memory_outbox m ON m.id=a.seq WHERE a.event<>'intermediate' \
                 ORDER BY a.seq DESC LIMIT ?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = query
            .query_map(params![limit as i64], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        for row in rows {
            let (seq, event, payload, summary, at) = row.map_err(|e| e.to_string())?;
            let payload: serde_json::Value =
                serde_json::from_str(&payload).unwrap_or(serde_json::Value::Null);
            result.push(
                serde_json::json!({"seq":seq,"event":event,"summary":summary,"payload":payload,"at":at}),
            );
        }
        result.reverse();
        Ok(result)
    }

    /// Audit records of the given event kinds with their summaries, oldest first. The kinds are
    /// fixed names from the program, never operator input.
    pub fn audit_of(&self, kinds: &[&str], limit: usize) -> Result<Vec<serde_json::Value>, String> {
        let marks = vec!["?"; kinds.len()].join(",");
        let sql = format!(
            "SELECT a.seq,a.event,a.payload,COALESCE(m.content,''),t.at FROM audit a LEFT JOIN audit_times t ON t.seq=a.seq \
             LEFT JOIN memory_outbox m ON m.id=a.seq WHERE a.event IN ({marks}) \
             ORDER BY a.seq DESC LIMIT {limit}"
        );
        let mut query = self.0.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = query
            .query_map(rusqlite::params_from_iter(kinds.iter()), |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        for row in rows {
            let (seq, event, payload, summary, at) = row.map_err(|e| e.to_string())?;
            let payload = serde_json::from_str(&payload).unwrap_or(serde_json::Value::Null);
            result.push(
                serde_json::json!({"seq":seq,"event":event,"summary":summary,"payload":payload,"at":at}),
            );
        }
        result.reverse();
        Ok(result)
    }

    pub fn count_events(&self, kinds: &[&str]) -> Result<usize, String> {
        let marks = vec!["?"; kinds.len()].join(",");
        self.0
            .query_row(
                &format!("SELECT COUNT(*) FROM audit WHERE event IN ({marks})"),
                rusqlite::params_from_iter(kinds.iter()),
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n as usize)
            .map_err(|e| e.to_string())
    }

    /// The newest `limit` audit payloads of one event kind, oldest first.
    pub fn audit(&self, event: &str, limit: usize) -> Result<Vec<serde_json::Value>, String> {
        let mut query = self
            .0
            .prepare("SELECT payload FROM audit WHERE event=?1 ORDER BY seq DESC LIMIT ?2")
            .map_err(|e| e.to_string())?;
        let rows = query
            .query_map(params![event, limit as i64], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        for row in rows {
            result.push(
                serde_json::from_str(&row.map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?,
            );
        }
        result.reverse();
        Ok(result)
    }

    pub fn task_events(&self, task: &str, attempt: u64) -> Result<Vec<serde_json::Value>, String> {
        let attempt = i64::try_from(attempt).map_err(|_| "attempt overflow")?;
        let mut query=self.0.prepare("SELECT e.value, t.at FROM task_events e LEFT JOIN task_event_times t ON t.task=e.task AND t.attempt=e.attempt AND t.seq=e.seq WHERE e.task=?1 AND e.attempt=?2 ORDER BY e.seq DESC LIMIT 1000").map_err(|e|e.to_string())?;
        let rows = query
            .query_map(params![task, attempt], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<i64>>(1)?))
            })
            .map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        let mut bytes = 0usize;
        for row in rows {
            let (value, at) = row.map_err(|e| e.to_string())?;
            bytes = bytes.saturating_add(value.len());
            if bytes > 1024 * 1024 && !result.is_empty() {
                break;
            }
            let mut event: serde_json::Value =
                serde_json::from_str(&value).map_err(|e| e.to_string())?;
            if let Some(at) = at {
                event["at"] = at.into();
            }
            result.push(event);
        }
        result.reverse();
        Ok(result)
    }

    /// GitHub #1169: reported (input, output) tokens of a task over every attempt, or None when nothing was reported.
    /// Per attempt the Result events are summed (Codex reports one per turn); without one, the last usage report counts.
    pub fn task_usage(&self, task: &str) -> Result<Option<(u64, u64)>, String> {
        let mut query = self.0.prepare("SELECT attempt, json_extract(value,'$.kind')='result', COALESCE(json_extract(value,'$.payload.usage.input_tokens'),json_extract(value,'$.payload.message.usage.input_tokens')), COALESCE(json_extract(value,'$.payload.usage.output_tokens'),json_extract(value,'$.payload.message.usage.output_tokens'),0) FROM task_events WHERE task=?1 AND COALESCE(json_extract(value,'$.payload.usage.input_tokens'),json_extract(value,'$.payload.message.usage.input_tokens')) IS NOT NULL ORDER BY attempt, seq").map_err(|e| e.to_string())?;
        let rows = query
            .query_map(params![task], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, bool>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        // attempt -> (summed results, last report)
        let mut attempts =
            std::collections::BTreeMap::<i64, (Option<(u64, u64)>, (u64, u64))>::new();
        for row in rows {
            let (attempt, result, input, output) = row.map_err(|e| e.to_string())?;
            let usage = (input.max(0) as u64, output.max(0) as u64);
            let entry = attempts.entry(attempt).or_default();
            if result {
                let sum = entry.0.get_or_insert((0, 0));
                *sum = (sum.0.saturating_add(usage.0), sum.1.saturating_add(usage.1));
            }
            entry.1 = usage;
        }
        Ok((!attempts.is_empty()).then(|| {
            attempts
                .values()
                .fold((0u64, 0u64), |total, (results, last)| {
                    let usage = results.unwrap_or(*last);
                    (
                        total.0.saturating_add(usage.0),
                        total.1.saturating_add(usage.1),
                    )
                })
        }))
    }

    pub fn record(
        &mut self,
        key: &str,
        value: &serde_json::Value,
        summary: &str,
    ) -> Result<(), String> {
        let tx = self.0.transaction().map_err(|e| e.to_string())?;
        record_transaction(&tx, key, value, summary)?;
        tx.commit().map_err(|e| e.to_string())
    }

    /// Append an immutable receipt once, with audit/outbox in the same transaction.
    pub fn record_once(
        &mut self,
        key: &str,
        value: &serde_json::Value,
        summary: &str,
    ) -> Result<bool, String> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let prior: Option<String> = tx
            .query_row("SELECT value FROM documents WHERE key=?1", [key], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| e.to_string())?;
        if let Some(prior) = prior {
            let prior: serde_json::Value =
                serde_json::from_str(&prior).map_err(|e| e.to_string())?;
            if prior != *value {
                return Err("immutable receipt content changed".into());
            }
            tx.commit().map_err(|e| e.to_string())?;
            return Ok(false);
        }
        record_transaction(&tx, key, value, summary)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(true)
    }
}

pub(crate) fn record_transaction(
    tx: &rusqlite::Transaction<'_>,
    key: &str,
    value: &serde_json::Value,
    summary: &str,
) -> Result<(), String> {
    let json = serde_json::to_string(value).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO documents VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![key, json],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO audit(event,payload) VALUES(?1,?2)",
        params![key, json],
    )
    .map_err(|e| e.to_string())?;
    let id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO memory_outbox(id,content) VALUES(?1,?2)",
        params![id, summary],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO memory_search(memory_id,content) VALUES(?1,?2)",
        params![id, summary],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
