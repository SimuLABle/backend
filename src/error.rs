use std::{io, path::PathBuf};

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{0} not found")]
    NotFound(&'static str),

    #[error(transparent)]
    Db(#[from] sea_orm::DbErr),
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[expect(dead_code)]
    #[error("environment variable `{0}` is not set")]
    MissingEnvVar(&'static str),

    #[error("cannot read secrets file `{}`: {source}", path.display())]
    SecretsFile { path: PathBuf, source: io::Error },

    #[error("invalid configuration: {0}")]
    Invalid(Box<figment::Error>),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiError::Db(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        (status, Json(json!({ "error": self.to_string() }))).into_response()
    }
}
