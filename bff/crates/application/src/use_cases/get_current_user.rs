use std::sync::Arc;

use domain::{SecretToken, User};

use crate::{AuthError, SessionAuthenticator, ports::UserRepository};

#[derive(Debug)]
pub struct CurrentUser {
    pub user: User,
    /// La app lo reenvía en un encabezado al hacer cambios.
    pub csrf_token: SecretToken,
}

pub struct GetCurrentUser {
    pub authenticator: Arc<SessionAuthenticator>,
    pub users: Arc<dyn UserRepository>,
}

impl GetCurrentUser {
    pub async fn execute(&self, token: &SecretToken) -> Result<CurrentUser, AuthError> {
        let session = self.authenticator.authenticate(token).await?;
        let user = self
            .users
            .find(&session.user_id)
            .await?
            .ok_or(AuthError::Unauthenticated)?;

        let now = self.authenticator.clock.now();
        self.authenticator
            .sessions
            .touch(&session.token_hash, now)
            .await?;

        Ok(CurrentUser {
            user,
            csrf_token: session.csrf_token,
        })
    }
}
