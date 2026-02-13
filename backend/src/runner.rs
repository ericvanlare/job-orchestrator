use std::sync::Arc;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::domain::job::JobStatus;
use crate::domain::tool;
use crate::store::Store;

static MAX_CONCURRENCY: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| {
    std::env::var("MAX_CONCURRENCY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8)
});

static SEMAPHORE: std::sync::LazyLock<Semaphore> =
    std::sync::LazyLock::new(|| Semaphore::new(*MAX_CONCURRENCY));

pub async fn run_job(state: Arc<Store>, job_id: Uuid) {
    let _permit = SEMAPHORE.acquire().await.expect("semaphore closed");

    let job = match state.get_job(job_id) {
        Some(j) => j,
        None => return,
    };

    state.update_job_status(job_id, JobStatus::Running, None, None);

    match tool::execute(&job.tool, &job.payload).await {
        Ok(result) => {
            state.update_job_status(job_id, JobStatus::Completed, Some(result), None);
        }
        Err(e) => {
            state.update_job_status(job_id, JobStatus::Failed, None, Some(e));
        }
    }
}
