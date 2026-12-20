use std::sync::Arc;

use domain::{SecretToken, Session, SessionPolicy};

use crate::{
    AuthError,
    ports::{Clock, SessionRepository, TokenService},
};

/// Convierte el token de la cookie en una sesión vigente.
pub struct SessionAuthenticator {
    pub sessions: Arc<dyn SessionRepository>,
    pub tokens: Arc<dyn TokenService>,
    pub clock: Arc<dyn Clock>,
    pub policy: SessionPolicy,
}

impl SessionAuthenticator {
    pub async fn authenticate(&self, token: &SecretToken) -> Result<Session, AuthError> {
        let token_hash = self.tokens.hash(token);
        let session = self
            .sessions
            .find(&token_hash)
            .await?
            .ok_or(AuthError::Unauthenticated)?;

        if !session.is_active(self.clock.now(), &self.policy) {
            self.sessions.delete(&token_hash).await?;
            return Err(AuthError::Unauthenticated);
        }
        Ok(session)
    }
}
