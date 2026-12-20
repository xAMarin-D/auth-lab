//! Recorre el sistema completo por HTTP, con SQLite y un proveedor OIDC falso.
#![allow(clippy::unwrap_used)]

mod fake_idp;

use std::{collections::HashMap, sync::Arc};

use domain::SecretToken;
use fake_idp::{CLIENT_ID, CODE, FakeIdp, Tampering};
use reqwest::{Client, Response, StatusCode, header, redirect::Policy};
use serde_json::Value;
use server::{Config, PublicUrl, build_router};
use tempfile::TempDir;
use tokio::net::TcpListener;
use url::Url;

struct TestServer {
    url: String,
    idp: Arc<FakeIdp>,
    _directory: TempDir,
}

impl TestServer {
    async fn start(tampering: Tampering) -> Self {
        let idp = FakeIdp::start(tampering).await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let bind_address = listener.local_addr().unwrap();
        let url = format!("http://localhost:{}", bind_address.port());
        let directory = tempfile::tempdir().unwrap();
        let router = build_router(&Config {
            public_url: PublicUrl::parse(&url).unwrap(),
            bind_address,
            database_path: directory.path().join("test.db"),
            web_dir: None,
            oidc_issuer: idp.issuer.clone(),
            oidc_client_id: CLIENT_ID.into(),
            oidc_client_secret: SecretToken::new("secreto"),
        })
        .await
        .unwrap();
        tokio::spawn(async move { axum::serve(listener, router).await });
        Self {
            url,
            idp,
            _directory: directory,
        }
    }

    async fn get(&self, browser: &Client, path: &str) -> Response {
        let url = format!("{}{path}", self.url);
        browser.get(url).send().await.unwrap()
    }

    /// Inicia el login, lo aprueba en el proveedor y devuelve la ruta de retorno.
    async fn approve_login(&self, browser: &Client) -> String {
        let response = self.get(browser, "/auth/login").await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let params = query_params(location(&response));
        assert_eq!(
            params["redirect_uri"],
            format!("{}/auth/callback", self.url)
        );
        self.idp.approve(&params);
        format!("/auth/callback?code={CODE}&state={}", params["state"])
    }

    async fn log_in(&self, browser: &Client) -> Response {
        let callback = self.approve_login(browser).await;
        self.get(browser, &callback).await
    }

    async fn is_logged_in(&self, browser: &Client) -> bool {
        self.get(browser, "/api/me").await.status() == StatusCode::OK
    }

    async fn log_out(&self, browser: &Client, csrf_token: Option<&str>) -> StatusCode {
        let mut request = browser.post(format!("{}/auth/logout", self.url));
        if let Some(token) = csrf_token {
            request = request.header("x-csrf-token", token);
        }
        request.send().await.unwrap().status()
    }
}

fn browser() -> Client {
    Client::builder()
        .cookie_store(true)
        .redirect(Policy::none())
        .build()
        .unwrap()
}

fn location(response: &Response) -> &str {
    response.headers()[header::LOCATION].to_str().unwrap()
}

fn query_params(url: &str) -> HashMap<String, String> {
    let url = Url::parse(url).unwrap();
    url.query_pairs().into_owned().collect()
}

#[tokio::test]
async fn user_logs_in_sees_the_profile_and_logs_out() {
    let server = TestServer::start(Tampering::None).await;
    let browser = browser();

    let response = server.log_in(&browser).await;
    assert_eq!(location(&response), "/");

    let response = server.get(&browser, "/api/me").await;
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let profile: Value = response.json().await.unwrap();
    assert_eq!(profile["email"], "ana@example.com");
    assert_eq!(profile["displayName"], "Ana");

    let csrf_token = profile["csrfToken"].as_str().unwrap();
    assert_eq!(
        server.log_out(&browser, Some(csrf_token)).await,
        StatusCode::NO_CONTENT
    );
    assert!(!server.is_logged_in(&browser).await);
}

#[tokio::test]
async fn session_cookie_is_hidden_from_javascript() {
    let server = TestServer::start(Tampering::None).await;

    let response = server.log_in(&browser()).await;

    let session_cookie = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap())
        .find(|cookie| cookie.starts_with("session="))
        .unwrap();
    assert!(session_cookie.contains("HttpOnly"));
    assert!(session_cookie.contains("SameSite=Lax"));
}

#[tokio::test]
async fn attack_tampered_id_tokens_are_rejected() {
    for tampering in [
        Tampering::WrongNonce,
        Tampering::WrongAudience,
        Tampering::WrongIssuer,
        Tampering::ExpiredToken,
        Tampering::InvalidSignature,
    ] {
        let server = TestServer::start(tampering).await;
        let browser = browser();

        let response = server.log_in(&browser).await;

        assert_eq!(location(&response), "/?login_error=1", "{tampering:?}");
        assert!(!server.is_logged_in(&browser).await, "{tampering:?}");
    }
}

#[tokio::test]
async fn attack_victim_cannot_be_logged_in_with_the_attackers_callback() {
    let server = TestServer::start(Tampering::None).await;
    let callback = server.approve_login(&browser()).await;
    let victim = browser();

    let response = server.get(&victim, &callback).await;

    assert_eq!(location(&response), "/?login_error=1");
    assert!(!server.is_logged_in(&victim).await);
}

#[tokio::test]
async fn attack_logout_with_a_forged_csrf_token_is_rejected() {
    let server = TestServer::start(Tampering::None).await;
    let browser = browser();
    server.log_in(&browser).await;

    assert_eq!(
        server.log_out(&browser, Some("falso")).await,
        StatusCode::FORBIDDEN
    );
    assert!(server.is_logged_in(&browser).await);
}

/// Es lo que lograría otro sitio con un formulario: el navegador adjunta la cookie,
/// pero no puede agregar el encabezado.
#[tokio::test]
async fn attack_logout_without_csrf_token_is_rejected() {
    let server = TestServer::start(Tampering::None).await;
    let browser = browser();
    server.log_in(&browser).await;

    assert_eq!(server.log_out(&browser, None).await, StatusCode::FORBIDDEN);
    assert!(server.is_logged_in(&browser).await);
}

#[tokio::test]
async fn cancelling_at_the_provider_returns_to_the_app_with_an_error() {
    let server = TestServer::start(Tampering::None).await;
    let browser = browser();
    server.approve_login(&browser).await;

    let response = server
        .get(&browser, "/auth/callback?error=access_denied")
        .await;

    assert_eq!(location(&response), "/?login_error=1");
}

#[tokio::test]
async fn profile_requires_a_session() {
    let server = TestServer::start(Tampering::None).await;

    let response = server.get(&browser(), "/api/me").await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
