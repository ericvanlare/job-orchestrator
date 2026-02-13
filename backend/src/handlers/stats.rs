use axum::Json;
use axum::extract::State;
use std::sync::Arc;

use crate::store::Store;

pub async fn get_stats(State(state): State<Arc<Store>>) -> Json<serde_json::Value> {
    let stats = state.get_stats();
    Json(serde_json::to_value(&stats).unwrap())
}
