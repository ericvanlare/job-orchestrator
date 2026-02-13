use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::domain::job::JobSpec;
use crate::runner;
use crate::store::Store;

#[derive(Debug, Deserialize)]
pub struct ListParams {
    pub limit: Option<usize>,
}

pub async fn create_job(
    State(state): State<Arc<Store>>,
    Json(spec): Json<JobSpec>,
) -> (StatusCode, Json<serde_json::Value>) {
    let job = state.create_job(spec);
    let job_id = job.id;
    let job_json = serde_json::to_value(&job).unwrap();

    let state_clone = Arc::clone(&state);
    tokio::spawn(async move {
        runner::run_job(state_clone, job_id).await;
    });

    (StatusCode::CREATED, Json(job_json))
}

pub async fn list_jobs(
    State(state): State<Arc<Store>>,
    Query(params): Query<ListParams>,
) -> Json<serde_json::Value> {
    let limit = params.limit.unwrap_or(50);
    let jobs = state.list_jobs(limit);
    Json(serde_json::to_value(&jobs).unwrap())
}

pub async fn get_job(
    State(state): State<Arc<Store>>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    match state.get_job(id) {
        Some(job) => Ok(Json(serde_json::to_value(&job).unwrap())),
        None => Err(StatusCode::NOT_FOUND),
    }
}
