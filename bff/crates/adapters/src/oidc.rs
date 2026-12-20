//! Proveedor de identidad OpenID Connect, por ejemplo Google.

use std::{fmt::Display, time::Duration};

use application::ports::{IdentityProvider, IdentityProviderError};
use async_trait::async_trait;
use domain::{ExternalIdentity, IdentityProfile, LoginAttempt, SecretToken};
use openidconnect::{
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet, EndpointNotSet,
    EndpointSet, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl,
    RequestTokenError, Scope, TokenResponse,
    core::{CoreAuthenticationFlow, CoreClient, CoreIdTokenClaims, CoreProviderMetadata},
    reqwest,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

type DiscoveredClient = CoreClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

#[derive(Debug, Clone)]
pub struct OidcSettings {
    pub issuer_url: String,
    pub client_id: String,
    pub client_secret: SecretToken,
    pub redirect_url: String,
}

pub struct OidcIdentityProvider {
    issuer_url: IssuerUrl,
    redirect_url: RedirectUrl,
    client_id: ClientId,
    client_secret: ClientSecret,
    http: reqwest::Client,
    metadata: CoreProviderMetadata,
}

impl OidcIdentityProvider {
    /// Descarga la configuración del proveedor. Falla al arrancar si no responde.
    pub async fn discover(settings: OidcSettings) -> Result<Self, IdentityProviderError> {
        let issuer_url = IssuerUrl::new(settings.issuer_url).map_err(unavailable)?;
        let redirect_url = RedirectUrl::new(settings.redirect_url).map_err(unavailable)?;
        let http = reqwest::Client::builder()
            // Seguir redirecciones permitiría que nos desvíen a otro servidor (SSRF).
            .redirect(reqwest::redirect::Policy::none())
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(unavailable)?;
        let metadata = fetch_metadata(&issuer_url, &http).await?;

        Ok(Self {
            issuer_url,
            redirect_url,
            client_id: ClientId::new(settings.client_id),
            client_secret: ClientSecret::new(settings.client_secret.expose().to_owned()),
            http,
            metadata,
        })
    }

    fn client(&self, metadata: CoreProviderMetadata) -> DiscoveredClient {
        CoreClient::from_provider_metadata(
            metadata,
            self.client_id.clone(),
            Some(self.client_secret.clone()),
        )
        .set_redirect_uri(self.redirect_url.clone())
    }
}

#[async_trait]
impl IdentityProvider for OidcIdentityProvider {
    fn authorization_url(&self, attempt: &LoginAttempt) -> Result<String, IdentityProviderError> {
        let verifier = PkceCodeVerifier::new(attempt.pkce_verifier.expose().to_owned());
        let state = CsrfToken::new(attempt.state.expose().to_owned());
        let nonce = Nonce::new(attempt.nonce.expose().to_owned());

        let (url, _, _) = self
            .client(self.metadata.clone())
            .authorize_url(
                CoreAuthenticationFlow::AuthorizationCode,
                move || state,
                move || nonce,
            )
            .add_scope(Scope::new("email".into()))
            .add_scope(Scope::new("profile".into()))
            .set_pkce_challenge(PkceCodeChallenge::from_code_verifier_sha256(&verifier))
            .url();
        Ok(url.into())
    }

    async fn authenticate(
        &self,
        code: &SecretToken,
        attempt: &LoginAttempt,
    ) -> Result<IdentityProfile, IdentityProviderError> {
        // Los proveedores rotan sus claves de firma, así que se piden en cada login.
        let metadata = fetch_metadata(&self.issuer_url, &self.http).await?;
        let client = self.client(metadata);

        let response = client
            .exchange_code(AuthorizationCode::new(code.expose().to_owned()))
            .map_err(unavailable)?
            .set_pkce_verifier(PkceCodeVerifier::new(
                attempt.pkce_verifier.expose().to_owned(),
            ))
            .request_async(&self.http)
            .await
            .map_err(|error| match error {
                RequestTokenError::ServerResponse(_) => rejected(error),
                _ => unavailable(error),
            })?;

        let id_token = response
            .id_token()
            .ok_or_else(|| rejected("la respuesta no incluye un ID token"))?;
        // Valida firma, emisor, audiencia, expiración y nonce.
        let claims = id_token
            .claims(
                &client.id_token_verifier(),
                &Nonce::new(attempt.nonce.expose().to_owned()),
            )
            .map_err(rejected)?;

        Ok(to_profile(claims))
        // Los tokens del proveedor se descartan aquí: solo interesaba la identidad.
    }
}

async fn fetch_metadata(
    issuer_url: &IssuerUrl,
    http: &reqwest::Client,
) -> Result<CoreProviderMetadata, IdentityProviderError> {
    CoreProviderMetadata::discover_async(issuer_url.clone(), http)
        .await
        .map_err(unavailable)
}

fn to_profile(claims: &CoreIdTokenClaims) -> IdentityProfile {
    let verified_email = claims
        .email()
        .filter(|_| claims.email_verified() == Some(true));
    IdentityProfile {
        identity: ExternalIdentity {
            issuer: claims.issuer().to_string(),
            subject: claims.subject().to_string(),
        },
        email: verified_email.map(|email| email.to_string()),
        display_name: claims
            .name()
            .and_then(|name| name.get(None))
            .map(|name| name.to_string()),
    }
}

fn rejected(error: impl Display) -> IdentityProviderError {
    IdentityProviderError::Rejected(error.to_string())
}

fn unavailable(error: impl Display) -> IdentityProviderError {
    IdentityProviderError::Unavailable(error.to_string())
}
