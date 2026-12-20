use async_trait::async_trait;
use domain::{
    IdentityProfile, LoginAttempt, SecretToken, Session, Timestamp, TokenHash, User, UserId,
};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("error de almacenamiento: {0}")]
pub struct RepositoryError(pub String);

#[derive(Debug, Error)]
pub enum IdentityProviderError {
    #[error("el proveedor rechazó la autenticación: {0}")]
    Rejected(String),
    #[error("el proveedor no está disponible: {0}")]
    Unavailable(String),
}

#[async_trait]
pub trait IdentityProvider: Send + Sync {
    /// Construye la URL de autorización. El adaptador deriva el
    /// `code_challenge` S256 a partir del verificador PKCE.
    fn authorization_url(&self, attempt: &LoginAttempt) -> Result<String, IdentityProviderError>;

    /// Canjea el código y valida el ID token completo: firma, emisor,
    /// audiencia, expiración y `nonce`.
    async fn authenticate(
        &self,
        code: &SecretToken,
        attempt: &LoginAttempt,
    ) -> Result<IdentityProfile, IdentityProviderError>;
}

#[async_trait]
pub trait LoginAttemptRepository: Send + Sync {
    async fn save(&self, attempt: &LoginAttempt) -> Result<(), RepositoryError>;

    /// Obtiene y elimina en una sola operación atómica: es de un solo uso.
    async fn take(&self, browser_hash: &TokenHash)
    -> Result<Option<LoginAttempt>, RepositoryError>;
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Si la identidad externa ya existe, actualiza su perfil y conserva el id
    /// original; si no, inserta `candidate`. Devuelve el usuario guardado.
    async fn upsert(&self, candidate: User) -> Result<User, RepositoryError>;

    async fn find(&self, id: &UserId) -> Result<Option<User>, RepositoryError>;
}

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn save(&self, session: &Session) -> Result<(), RepositoryError>;

    async fn find(&self, token_hash: &TokenHash) -> Result<Option<Session>, RepositoryError>;

    /// Actualiza la actividad solo si la sesión aún existe; nunca la recrea.
    async fn touch(&self, token_hash: &TokenHash, now: Timestamp) -> Result<(), RepositoryError>;

    async fn delete(&self, token_hash: &TokenHash) -> Result<(), RepositoryError>;
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

pub trait TokenService: Send + Sync {
    /// Token impredecible, con al menos 256 bits de un generador criptográfico
    /// y apto para usarse como verificador PKCE.
    fn generate(&self) -> SecretToken;

    fn hash(&self, token: &SecretToken) -> TokenHash;
}
