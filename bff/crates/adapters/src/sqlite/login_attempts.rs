use application::ports::{LoginAttemptRepository, RepositoryError};
use async_trait::async_trait;
use domain::{LoginAttempt, SecretToken, TokenHash};
use sqlx::FromRow;

use super::{SqliteStore, from_column, repository_error, to_column};

#[derive(FromRow)]
struct LoginAttemptRow {
    browser_hash: String,
    state: String,
    nonce: String,
    pkce_verifier: String,
    expires_at: i64,
}

impl From<LoginAttemptRow> for LoginAttempt {
    fn from(row: LoginAttemptRow) -> Self {
        Self {
            browser_hash: TokenHash::new(row.browser_hash),
            state: SecretToken::new(row.state),
            nonce: SecretToken::new(row.nonce),
            pkce_verifier: SecretToken::new(row.pkce_verifier),
            expires_at: from_column(row.expires_at),
        }
    }
}

#[async_trait]
impl LoginAttemptRepository for SqliteStore {
    async fn save(&self, attempt: &LoginAttempt) -> Result<(), RepositoryError> {
        self.purge_attempts_expired_before(attempt).await?;
        sqlx::query(
            "INSERT INTO login_attempts (browser_hash, state, nonce, pkce_verifier, expires_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(attempt.browser_hash.as_str())
        .bind(attempt.state.expose())
        .bind(attempt.nonce.expose())
        .bind(attempt.pkce_verifier.expose())
        .bind(to_column(attempt.expires_at))
        .execute(&self.pool)
        .await
        .map_err(repository_error)?;
        Ok(())
    }

    async fn take(
        &self,
        browser_hash: &TokenHash,
    ) -> Result<Option<LoginAttempt>, RepositoryError> {
        let row: Option<LoginAttemptRow> = sqlx::query_as(
            "DELETE FROM login_attempts WHERE browser_hash = ?
             RETURNING browser_hash, state, nonce, pkce_verifier, expires_at",
        )
        .bind(browser_hash.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(repository_error)?;
        Ok(row.map(LoginAttempt::from))
    }
}

impl SqliteStore {
    /// Evita que los intentos abandonados se acumulen. La hora de creación del
    /// intento nuevo es su expiración menos su duración.
    async fn purge_attempts_expired_before(
        &self,
        attempt: &LoginAttempt,
    ) -> Result<(), RepositoryError> {
        let lifetime = i64::try_from(LoginAttempt::LIFETIME.as_secs()).unwrap_or(i64::MAX);
        let created_at = to_column(attempt.expires_at).saturating_sub(lifetime);
        sqlx::query("DELETE FROM login_attempts WHERE expires_at <= ?")
            .bind(created_at)
            .execute(&self.pool)
            .await
            .map_err(repository_error)?;
        Ok(())
    }
}
