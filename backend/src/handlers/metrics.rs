use axum::extract::State;
use std::sync::Arc;

use crate::store::Store;

pub async fn get_metrics(State(state): State<Arc<Store>>) -> String {
    state.encode_metrics()
}
