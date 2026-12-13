
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use shared::ApiError;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),

    #[error("{0}")]
    Conflict(String),

    #[error("monitor not found")]
    NotFound,

    #[error("something went wrong")]
    InternalServerError(String),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::Database(db_err)
                if db_err.is_unique_violation() =>
            {
                AppError::Conflict("monitor already exists".to_string())
            }
            _ => AppError::InternalServerError(err.to_string()),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Conflict(_) => StatusCode::CONFLICT,
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::InternalServerError(err) => {
                tracing::error!("Internal server error: {err}");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        let body = ApiError {
            error: self.to_string(),
        };

        (status, Json(body)).into_response()
    }
}
