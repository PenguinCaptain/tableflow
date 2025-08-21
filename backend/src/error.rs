use async_graphql::ErrorExtensions;
use thiserror::Error;
use tracing::error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] diesel::result::Error),

    #[error("Connection pool error: {0}")]
    Pool(#[from] diesel::r2d2::PoolError),

    #[error("Environment variable error: {0}")]
    Env(#[from] std::env::VarError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Authentication error: {0}")]
    Authentication(String),

    #[error("Internal server error: {0}")]
    Internal(String),
}

// impl IntoResponse for AppError {
//     fn into_response(self) -> Response {
//         let (status, error_message) = match &self {
//             AppError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
//             AppError::Pool(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database connection error"),
//             AppError::Env(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Configuration error"),
//             AppError::Serialization(_) => (StatusCode::BAD_REQUEST, "Invalid request format"),
//             AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.as_str()),
//             AppError::Validation(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
//             AppError::Authentication(msg) => (StatusCode::UNAUTHORIZED, msg.as_str()),
//             AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.as_str()),
//         };

//         let body = Json(json!({
//             "error": error_message,
//             "message": self.to_string()
//         }));
//         error!(kind = ?self, status = ?status, message = %self);

//         (status, body).into_response()
//     }
// }

impl ErrorExtensions for AppError {
    fn extend(&self) -> async_graphql::Error {
        error!(kind = ?self, message = %self);
        async_graphql::Error::new(self.to_string()).extend_with(|_e, d| match self {
            AppError::Database(_) => d.set("code", "DATABASE_ERROR"),
            AppError::Pool(_) => d.set("code", "POOL_ERROR"),
            AppError::Env(_) => d.set("code", "ENV_ERROR"),
            AppError::Serialization(_) => d.set("code", "SERIALIZATION_ERROR"),
            AppError::NotFound(msg) => {
                d.set("code", "NOT_FOUND_ERROR");
                d.set("message", msg);
            }
            AppError::Validation(msg) => {
                d.set("code", "VALIDATION_ERROR");
                d.set("message", msg);
            }
            AppError::Authentication(msg) => {
                d.set("code", "AUTHENTICATION_ERROR");
                d.set("message", msg);
            }
            AppError::Internal(_) => d.set("code", "INTERNAL_ERROR"),
        })
    }
}

// Note: async_graphql::Error already has a blanket From implementation
// so we don't need to implement it manually

pub type Result<T> = std::result::Result<T, AppError>;
