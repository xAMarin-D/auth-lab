//! Proveedor OIDC falso que firma tokens reales, con fallas a pedido.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

use axum::{
    Form, Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{Duration, Utc};
use openidconnect::{
    Audience, EmptyAdditionalClaims, EndUserEmail, EndUserName, IssuerUrl, JsonWebKeyId,
    LocalizedClaim, Nonce, PrivateSigningKey, StandardClaims, SubjectIdentifier,
    core::{
        CoreIdToken, CoreIdTokenClaims, CoreJsonWebKeySet, CoreJwsSigningAlgorithm,
        CoreRsaPrivateSigningKey,
    },
};
use rsa::{
    RsaPrivateKey,
    pkcs1::{EncodeRsaPrivateKey, LineEnding},
    rand_core::OsRng,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;

pub const CLIENT_ID: &str = "cliente-de-prueba";
pub const CODE: &str = "codigo-de-prueba";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tampering {
    None,
    WrongNonce,
    WrongAudience,
    WrongIssuer,
    ExpiredToken,
    InvalidSignature,
}

/// Lo que el proveedor recuerda de la petición de autorización.
struct Grant {
    nonce: String,
    code_challenge: String,
}

pub struct FakeIdp {
    pub issuer: String,
    tampering: Tampering,
    grant: Mutex<Option<Grant>>,
}

impl FakeIdp {
    pub async fn start(tampering: Tampering) -> Arc<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let idp = Arc::new(Self {
            issuer: format!("http://{}", listener.local_addr().unwrap()),
            tampering,
            grant: Mutex::new(None),
        });
        let router = Router::new()
            .route("/.well-known/openid-configuration", get(discovery))
            .route("/jwks", get(jwks))
            .route("/token", post(token))
            .with_state(idp.clone());
        tokio::spawn(async move { axum::serve(listener, router).await });
        idp
    }

    /// Simula que el usuario aprueba el acceso en la página del proveedor.
    pub fn approve(&self, authorization_params: &HashMap<String, String>) {
        assert_eq!(authorization_params["code_challenge_method"], "S256");
        *self.grant.lock().unwrap() = Some(Grant {
            nonce: authorization_params["nonce"].clone(),
            code_challenge: authorization_params["code_challenge"].clone(),
        });
    }

    fn id_token(&self, nonce: String) -> String {
        let pick = |tampering, bad: &str, good: &str| {
            let value = if self.tampering == tampering {
                bad
            } else {
                good
            };
            value.to_owned()
        };
        let expires_in = match self.tampering {
            Tampering::ExpiredToken => Duration::hours(-1),
            _ => Duration::minutes(5),
        };
        let mut name = LocalizedClaim::new();
        name.insert(None, EndUserName::new("Ana".into()));

        let claims = CoreIdTokenClaims::new(
            IssuerUrl::new(pick(
                Tampering::WrongIssuer,
                "https://otro.test",
                &self.issuer,
            ))
            .unwrap(),
            vec![Audience::new(pick(
                Tampering::WrongAudience,
                "otra-app",
                CLIENT_ID,
            ))],
            Utc::now() + expires_in,
            Utc::now(),
            StandardClaims::new(SubjectIdentifier::new("123".into()))
                .set_email(Some(EndUserEmail::new("ana@example.com".into())))
                .set_email_verified(Some(true))
                .set_name(Some(name)),
            EmptyAdditionalClaims {},
        )
        .set_nonce(Some(Nonce::new(pick(
            Tampering::WrongNonce,
            "otro-nonce",
            &nonce,
        ))));
        let token = CoreIdToken::new(
            claims,
            &signing_key(),
            CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256,
            None,
            None,
        )
        .unwrap()
        .to_string();

        match self.tampering {
            Tampering::InvalidSignature => with_forged_signature(&token),
            _ => token,
        }
    }
}

/// Se genera al ejecutar los tests: un repositorio nunca debe contener claves privadas.
fn signing_key() -> CoreRsaPrivateSigningKey {
    static PEM: OnceLock<String> = OnceLock::new();
    let pem = PEM.get_or_init(|| {
        let key = RsaPrivateKey::new(&mut OsRng, 2048).unwrap();
        key.to_pkcs1_pem(LineEnding::LF).unwrap().to_string()
    });
    CoreRsaPrivateSigningKey::from_pem(pem, Some(JsonWebKeyId::new("test".into()))).unwrap()
}

fn with_forged_signature(token: &str) -> String {
    let (content, _) = token.rsplit_once('.').unwrap();
    format!("{content}.{}", URL_SAFE_NO_PAD.encode([0_u8; 256]))
}

async fn discovery(State(idp): State<Arc<FakeIdp>>) -> Json<Value> {
    let issuer = &idp.issuer;
    Json(json!({
        "issuer": issuer,
        "authorization_endpoint": format!("{issuer}/authorize"),
        "token_endpoint": format!("{issuer}/token"),
        "jwks_uri": format!("{issuer}/jwks"),
        "response_types_supported": ["code"],
        "subject_types_supported": ["public"],
        "id_token_signing_alg_values_supported": ["RS256"],
    }))
}

async fn jwks() -> Json<CoreJsonWebKeySet> {
    Json(CoreJsonWebKeySet::new(vec![
        signing_key().as_verification_key(),
    ]))
}

async fn token(
    State(idp): State<Arc<FakeIdp>>,
    Form(params): Form<HashMap<String, String>>,
) -> (StatusCode, Json<Value>) {
    let grant = idp.grant.lock().unwrap().take();
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(&params["code_verifier"]));
    match grant {
        Some(grant) if params["code"] == CODE && grant.code_challenge == challenge => (
            StatusCode::OK,
            Json(json!({
                "access_token": "acceso",
                "token_type": "Bearer",
                "id_token": idp.id_token(grant.nonce),
            })),
        ),
        _ => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_grant" })),
        ),
    }
}
