use std::sync::Arc;

use domain::{SecretToken, Session, User, UserId};

use crate::{
    AuthError,
    ports::{
        Clock, IdentityProvider, LoginAttemptRepository, SessionRepository, TokenService,
        UserRepository,
    },
};

#[derive(Debug)]
pub struct LoginCallback {
    pub browser_token: SecretToken,
    pub state: SecretToken,
    pub code: SecretToken,
}

pub struct CompleteLogin {
    pub provider: Arc<dyn IdentityProvider>,
    pub attempts: Arc<dyn LoginAttemptRepository>,
    pub users: Arc<dyn UserRepository>,
    pub sessions: Arc<dyn SessionRepository>,
    pub tokens: Arc<dyn TokenService>,
    pub clock: Arc<dyn Clock>,
}

impl CompleteLogin {
    /// Devuelve el token de la nueva sesión, destinado a una cookie `HttpOnly`.
    pub async fn execute(&self, callback: LoginCallback) -> Result<SecretToken, AuthError> {
        let browser_hash = self.tokens.hash(&callback.browser_token);
        let attempt = self
            .attempts
            .take(&browser_hash)
            .await?
            .ok_or(AuthError::InvalidLoginAttempt)?;
        attempt.verify(&callback.state, self.clock.now())?;

        let profile = self.provider.authenticate(&callback.code, &attempt).await?;
        let candidate = User {
            id: UserId::new(self.tokens.generate().expose()),
            profile,
        };
        let user = self.users.upsert(candidate).await?;

        self.open_session(user.id).await
    }

    /// Siempre genera un token nuevo, lo que evita la fijación de sesión.
    async fn open_session(&self, user_id: UserId) -> Result<SecretToken, AuthError> {
        let token = self.tokens.generate();
        let now = self.clock.now();
        let session = Session {
            token_hash: self.tokens.hash(&token),
            user_id,
            csrf_token: self.tokens.generate(),
            created_at: now,
            last_seen_at: now,
        };
        self.sessions.save(&session).await?;
        Ok(token)
    }
}
