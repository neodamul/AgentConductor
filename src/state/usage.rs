use super::Store;
use rusqlite::params;

impl Store {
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
}
