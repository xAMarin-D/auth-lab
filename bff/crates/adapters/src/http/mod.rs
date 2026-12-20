//! Entrada HTTP: traduce peticiones a casos de uso.

mod cookies;
mod error;
mod handlers;

use std::{path::Path, sync::Arc};

use application::{BeginLogin, CompleteLogin, GetCurrentUser, Logout};
use axum::{
    Router,
    http::{HeaderName, HeaderValue, header},
    routing::{get, post},
};
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};

pub use cookies::CookiePolicy;

pub const CALLBACK_PATH: &str = "/auth/callback";

pub struct HttpState {
    pub begin_login: BeginLogin,
    pub complete_login: CompleteLogin,
    pub get_current_user: GetCurrentUser,
    pub logout: Logout,
    pub cookies: CookiePolicy,
}

/// La app web se sirve desde el mismo origen, así que no hace falta CORS.
pub fn router(state: HttpState, web_dir: Option<&Path>) -> Router {
    let api = Router::new()
        .route("/auth/login", get(handlers::begin_login))
        .route(CALLBACK_PATH, get(handlers::complete_login))
        .route("/auth/logout", post(handlers::logout))
        .route("/api/me", get(handlers::current_user))
        .layer(response_header(header::CACHE_CONTROL, "no-store"))
        .with_state(Arc::new(state));

    let app = match web_dir {
        Some(directory) => api.fallback_service(ServeDir::new(directory)),
        None => api,
    };
    app.layer(response_header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(response_header(header::REFERRER_POLICY, "no-referrer"))
        .layer(response_header(
            header::CONTENT_SECURITY_POLICY,
            "frame-ancestors 'none'",
        ))
}

fn response_header(name: HeaderName, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::overriding(name, HeaderValue::from_static(value))
}
