use domain::LoginAttemptError;
use thiserror::Error;

use crate::ports::{IdentityProviderError, RepositoryError};

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("el intento de inicio de sesión no es válido")]
    InvalidLoginAttempt,
    #[error("no hay una sesión activa")]
    Unauthenticated,
    #[error("el token CSRF no es válido")]
    InvalidCsrfToken,
    #[error(transparent)]
    IdentityProvider(#[from] IdentityProviderError),
    #[error(transparent)]
    Repository(#[from] RepositoryError),
}

impl From<LoginAttemptError> for AuthError {
    /// Hacia afuera no se distingue el motivo, para no dar pistas.
    fn from(_: LoginAttemptError) -> Self {
        Self::InvalidLoginAttempt
    }
}
