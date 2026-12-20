use std::sync::Arc;

use application::{AuthError, CurrentUser, LoginCallback};
use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Redirect},
};
use axum_extra::extract::cookie::CookieJar;
use domain::SecretToken;
use serde::{Deserialize, Serialize};

use super::{HttpState, error::ApiError};

const CSRF_HEADER: &str = "x-csrf-token";
const APP_URL: &str = "/";
const LOGIN_FAILED_URL: &str = "/?login_error=1";

pub async fn begin_login(
    State(state): State<Arc<HttpState>>,
    jar: CookieJar,
) -> Result<impl IntoResponse, ApiError> {
    let started = state.begin_login.execute().await?;
    let jar = state
        .cookies
        .with_browser_token(jar, &started.browser_token);
    Ok((jar, Redirect::to(&started.authorization_url)))
}

/// Faltan `code` o `state` cuando el usuario cancela en el proveedor.
#[derive(Deserialize)]
pub struct CallbackParams {
    code: Option<String>,
    state: Option<String>,
}

/// Aquí llega el navegador, no la app: los errores también redirigen.
pub async fn complete_login(
    State(state): State<Arc<HttpState>>,
    Query(params): Query<CallbackParams>,
    jar: CookieJar,
) -> impl IntoResponse {
    let result = match login_callback(&state, &jar, params) {
        Some(callback) => state.complete_login.execute(callback).await,
        None => Err(AuthError::InvalidLoginAttempt),
    };

    let jar = state.cookies.without_browser_token(jar);
    match result {
        Ok(token) => (
            state.cookies.with_session(jar, &token),
            Redirect::to(APP_URL),
        ),
        Err(error) => {
            tracing::warn!(%error, "no se completó el inicio de sesión");
            (jar, Redirect::to(LOGIN_FAILED_URL))
        }
    }
}

fn login_callback(
    state: &HttpState,
    jar: &CookieJar,
    params: CallbackParams,
) -> Option<LoginCallback> {
    Some(LoginCallback {
        browser_token: state.cookies.browser_token(jar)?,
        state: SecretToken::new(params.state?),
        code: SecretToken::new(params.code?),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentUserResponse {
    email: Option<String>,
    display_name: Option<String>,
    csrf_token: String,
}

impl From<CurrentUser> for CurrentUserResponse {
    fn from(current: CurrentUser) -> Self {
        Self {
            email: current.user.profile.email,
            display_name: current.user.profile.display_name,
            csrf_token: current.csrf_token.expose().to_owned(),
        }
    }
}

pub async fn current_user(
    State(state): State<Arc<HttpState>>,
    jar: CookieJar,
) -> Result<Json<CurrentUserResponse>, ApiError> {
    let token = require_session_token(&state, &jar)?;
    let current = state.get_current_user.execute(&token).await?;
    Ok(Json(current.into()))
}

pub async fn logout(
    State(state): State<Arc<HttpState>>,
    jar: CookieJar,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let token = require_session_token(&state, &jar)?;
    let csrf_token = headers
        .get(CSRF_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(SecretToken::new)
        .ok_or(AuthError::InvalidCsrfToken)?;

    state.logout.execute(&token, &csrf_token).await?;
    Ok((state.cookies.without_session(jar), StatusCode::NO_CONTENT))
}

fn require_session_token(state: &HttpState, jar: &CookieJar) -> Result<SecretToken, AuthError> {
    state
        .cookies
        .session_token(jar)
        .ok_or(AuthError::Unauthenticated)
}
