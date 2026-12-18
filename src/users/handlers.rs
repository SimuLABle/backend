use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
};
use uuid::Uuid;

use crate::{
    AppState,
    error::ApiError,
    users::{dto::UserResponse, queries},
};

pub async fn find_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<UserResponse>, ApiError> {
    let result = queries::find_by_id(&state.db, id).await?;

    match result {
        Some(user) => Ok(Json(user.into())),
        None => Err(ApiError::NotFound("user")),
    }
}
