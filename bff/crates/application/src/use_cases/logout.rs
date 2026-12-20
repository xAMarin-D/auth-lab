use std::sync::Arc;

use domain::SecretToken;

use crate::{AuthError, SessionAuthenticator};

pub struct Logout {
    pub authenticator: Arc<SessionAuthenticator>,
}

impl Logout {
    pub async fn execute(
        &self,
        token: &SecretToken,
        csrf_token: &SecretToken,
    ) -> Result<(), AuthError> {
        let session = self.authenticator.authenticate(token).await?;
        if !session.csrf_token.matches(csrf_token) {
            return Err(AuthError::InvalidCsrfToken);
        }
        self.authenticator
            .sessions
            .delete(&session.token_hash)
            .await?;
        Ok(())
    }
}
