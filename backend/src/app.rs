use axum::Router;
use axum::routing::get;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::handlers;
use crate::store::Store;

pub fn build_router(state: Arc<Store>) -> Router {
    Router::new()
        .route("/api/healthz", get(handlers::healthz::healthz))
        .route("/api/jobs", get(handlers::jobs::list_jobs).post(handlers::jobs::create_job))
        .route("/api/jobs/{id}", get(handlers::jobs::get_job))
        .route("/api/stats", get(handlers::stats::get_stats))
        .route("/api/metrics", get(handlers::metrics::get_metrics))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
