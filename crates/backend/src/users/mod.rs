use std::sync::Arc;

use axum::{Router, routing::get};

use crate::AppState;

pub mod dto;
mod handlers;
pub(crate) mod queries;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/users/{id}", get(handlers::find_by_id))
}
