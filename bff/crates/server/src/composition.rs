use std::sync::Arc;

use adapters::{
    http::{self, CookiePolicy, HttpState},
    oidc::{OidcIdentityProvider, OidcSettings},
    sqlite::SqliteStore,
    system::{CryptoTokenService, SystemClock},
};
use anyhow::{Context, Result};
use application::{BeginLogin, CompleteLogin, GetCurrentUser, Logout, SessionAuthenticator};
use axum::Router;
use domain::SessionPolicy;

use crate::Config;

/// Crea los adaptadores y los inyecta en los casos de uso.
pub async fn build_router(config: &Config) -> Result<Router> {
    let policy = SessionPolicy::default();
    let clock = Arc::new(SystemClock);
    let tokens = Arc::new(CryptoTokenService);
    let store = Arc::new(
        SqliteStore::open(&config.database_path)
            .await
            .context("no se pudo abrir la base de datos")?,
    );
    let provider = Arc::new(
        OidcIdentityProvider::discover(OidcSettings {
            issuer_url: config.oidc_issuer.clone(),
            client_id: config.oidc_client_id.clone(),
            client_secret: config.oidc_client_secret.clone(),
            redirect_url: config.public_url.join(http::CALLBACK_PATH),
        })
        .await
        .context("no se pudo contactar al proveedor OIDC")?,
    );
    let authenticator = Arc::new(SessionAuthenticator {
        sessions: store.clone(),
        tokens: tokens.clone(),
        clock: clock.clone(),
        policy,
    });

    let state = HttpState {
        begin_login: BeginLogin {
            provider: provider.clone(),
            attempts: store.clone(),
            tokens: tokens.clone(),
            clock: clock.clone(),
        },
        complete_login: CompleteLogin {
            provider,
            attempts: store.clone(),
            users: store.clone(),
            sessions: store.clone(),
            tokens,
            clock,
        },
        get_current_user: GetCurrentUser {
            authenticator: authenticator.clone(),
            users: store,
        },
        logout: Logout { authenticator },
        cookies: CookiePolicy {
            secure: config.public_url.is_secure(),
            session_lifetime: policy.absolute_timeout,
        },
    };
    Ok(http::router(state, config.web_dir.as_deref()))
}
