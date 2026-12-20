use std::sync::Arc;

use domain::{LoginAttempt, SecretToken};

use crate::{
    AuthError,
    ports::{Clock, IdentityProvider, LoginAttemptRepository, TokenService},
};

#[derive(Debug)]
pub struct LoginStarted {
    pub authorization_url: String,
    /// Va en una cookie `HttpOnly` temporal y liga el intento a este navegador.
    pub browser_token: SecretToken,
}

pub struct BeginLogin {
    pub provider: Arc<dyn IdentityProvider>,
    pub attempts: Arc<dyn LoginAttemptRepository>,
    pub tokens: Arc<dyn TokenService>,
    pub clock: Arc<dyn Clock>,
}

impl BeginLogin {
    pub async fn execute(&self) -> Result<LoginStarted, AuthError> {
        let browser_token = self.tokens.generate();
        let attempt = LoginAttempt {
            browser_hash: self.tokens.hash(&browser_token),
            state: self.tokens.generate(),
            nonce: self.tokens.generate(),
            pkce_verifier: self.tokens.generate(),
            expires_at: self.clock.now().plus(LoginAttempt::LIFETIME),
        };

        let authorization_url = self.provider.authorization_url(&attempt)?;
        self.attempts.save(&attempt).await?;

        Ok(LoginStarted {
            authorization_url,
            browser_token,
        })
    }
}
