use application::AuthError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub struct ApiError(pub AuthError);

impl From<AuthError> for ApiError {
    fn from(error: AuthError) -> Self {
        Self(error)
    }
}

impl IntoResponse for ApiError {
    /// El detalle queda en el log; el cliente recibe solo un código estable.
    fn into_response(self) -> Response {
        let (status, code) = match &self.0 {
            AuthError::InvalidLoginAttempt => (StatusCode::BAD_REQUEST, "invalid_login_attempt"),
            AuthError::Unauthenticated => (StatusCode::UNAUTHORIZED, "unauthenticated"),
            AuthError::InvalidCsrfToken => (StatusCode::FORBIDDEN, "invalid_csrf_token"),
            AuthError::IdentityProvider(_) => (StatusCode::BAD_GATEWAY, "identity_provider"),
            AuthError::Repository(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        };
        if status.is_server_error() {
            tracing::error!(error = %self.0, "falló la petición");
        }
        (status, Json(json!({ "error": code }))).into_response()
    }
}
