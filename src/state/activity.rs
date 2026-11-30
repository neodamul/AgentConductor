use super::{Store, record_transaction};
use rusqlite::{OptionalExtension, TransactionBehavior};
use serde_json::{Value, json};

impl Store {
    /// Preserve each changed error with its arrival time in the same transaction as the snapshot.
    pub fn record_workflow(&mut self, value: &Value, summary: &str) -> Result<(), String> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let previous: Option<String> = tx
            .query_row(
                "SELECT value FROM documents WHERE key='workflow'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let previous: Value = previous
            .map(|value| serde_json::from_str(&value))
            .transpose()
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        for (task, old) in [(value, &previous)].into_iter().chain(
            value["tasks"].as_array().into_iter().flatten().map(|task| {
                let old = previous["tasks"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|old| old["id"] == task["id"]);
                (task, old.unwrap_or(&Value::Null))
            }),
        ) {
            if let Some(error) = task["error"].as_str().filter(|error| !error.is_empty())
                && (task["error"] != old["error"] || task["attempt"] != old["attempt"])
            {
                let kind = if task["id"].is_null()
                    && value["verification_attempt"].as_u64().unwrap_or(0) > 0
                    && value["tasks"]
                        .as_array()
                        .is_some_and(|tasks| tasks.iter().all(|task| task["status"] == "completed"))
                {
                    "verification_failed"
                } else {
                    "error"
                };
                record_transaction(
                    &tx,
                    "coordinator_report",
                    &json!({"task":task["id"],"kind":kind,"text":error}),
                    "Coordinator reported a workflow error",
                )?;
            }
        }
        record_transaction(&tx, "workflow", value, summary)?;
        tx.commit().map_err(|e| e.to_string())
    }

    pub(crate) fn activity_feedback_time(
        &self,
        task: &str,
        feedback: &str,
    ) -> Result<Option<i64>, String> {
        self.0
            .query_row(
                "SELECT t.at FROM audit a JOIN audit_times t ON t.seq=a.seq WHERE
             (a.event='review_feedback' OR a.event LIKE 'active_feedback_applied/%')
             AND json_extract(a.payload,'$.task')=?1 AND json_extract(a.payload,'$.feedback')=?2
             OR a.event='coordinator_review' AND EXISTS(SELECT 1
                FROM json_each(a.payload,'$.proposal.revisions') r
                WHERE json_extract(r.value,'$.task')=?1 AND json_extract(r.value,'$.feedback')=?2)
             ORDER BY a.seq DESC LIMIT 1",
                [task, feedback],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())
    }

    /// Report bodies stay local and use the same audit timestamps as the Activity rows.
    pub(crate) fn coordinator_reports(&self, task: Option<&str>) -> Result<Vec<Value>, String> {
        let records = self.audit_of(
            &[
                "coordinator_report",
                "coordinator_review",
                "coordinator_request",
            ],
            200,
        )?;
        Ok(records
            .iter()
            .filter_map(|record| {
                let payload = &record["payload"];
                let (kind, text) = match record["event"].as_str()? {
                    "coordinator_report" if payload["task"].as_str() == task => {
                        (payload["kind"].as_str()?, payload["text"].as_str()?)
                    }
                    "coordinator_review" => {
                        let revisions = payload.pointer("/proposal/revisions")?.as_array()?;
                        if let Some(task) = task
                            && !revisions.is_empty()
                            && !revisions.iter().any(|revision| revision["task"] == task)
                        {
                            return None;
                        }
                        ("review", payload.pointer("/proposal/summary")?.as_str()?)
                    }
                    "coordinator_request" if task.is_none() => match payload["status"].as_str()? {
                        "completed" => ("review", payload["summary"].as_str()?),
                        "failed" => ("error", payload["error"].as_str()?),
                        _ => return None,
                    },
                    _ => return None,
                };
                (!text.trim().is_empty()).then(|| {
                    json!({
                        "seq":record["seq"],"at":record["at"],"kind":kind,
                        "text":text
                    })
                })
            })
            .collect())
    }
}
