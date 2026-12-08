use crate::failure_policy::lease_contention;
use std::time::{Duration, Instant};

/// Workflow jobs share one two-minute contention budget. Ordinary lock probes
/// still return quickly so UI polls do not park behind a long-running operation.
const WAIT_LIMIT: Duration = Duration::from_secs(120);
const RETRY_DELAY: Duration = Duration::from_millis(50);

pub struct LeaseWait {
    deadline: Instant,
}

impl Default for LeaseWait {
    fn default() -> Self {
        Self::new()
    }
}

impl LeaseWait {
    pub fn new() -> Self {
        Self {
            deadline: Instant::now() + WAIT_LIMIT,
        }
    }

    fn delay<T>(&self, result: &Result<T, String>) -> Option<Duration> {
        if !matches!(result, Err(error) if lease_contention(error)) {
            return None;
        }
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        (!remaining.is_zero()).then_some(remaining.min(RETRY_DELAY))
    }

    pub fn sync<T>(&self, mut attempt: impl FnMut() -> Result<T, String>) -> Result<T, String> {
        loop {
            let result = attempt();
            let Some(delay) = self.delay(&result) else {
                return result;
            };
            std::thread::sleep(delay);
        }
    }

    pub async fn asynchronous<T, F>(&self, mut attempt: impl FnMut() -> F) -> Result<T, String>
    where
        F: Future<Output = Result<T, String>>,
    {
        loop {
            let result = attempt().await;
            let Some(delay) = self.delay(&result) else {
                return result;
            };
            tokio::time::sleep(delay).await;
        }
    }
}
