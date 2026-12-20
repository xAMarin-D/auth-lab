use application::ports::{RepositoryError, SessionRepository};
use async_trait::async_trait;
use domain::{SecretToken, Session, Timestamp, TokenHash, UserId};
use sqlx::FromRow;

use super::{SqliteStore, from_column, repository_error, to_column};

#[derive(FromRow)]
struct SessionRow {
    token_hash: String,
    user_id: String,
    csrf_token: String,
    created_at: i64,
    last_seen_at: i64,
}

impl From<SessionRow> for Session {
    fn from(row: SessionRow) -> Self {
        Self {
            token_hash: TokenHash::new(row.token_hash),
            user_id: UserId::new(row.user_id),
            csrf_token: SecretToken::new(row.csrf_token),
            created_at: from_column(row.created_at),
            last_seen_at: from_column(row.last_seen_at),
        }
    }
}

#[async_trait]
impl SessionRepository for SqliteStore {
    async fn save(&self, session: &Session) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO sessions (token_hash, user_id, csrf_token, created_at, last_seen_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(session.token_hash.as_str())
        .bind(session.user_id.as_str())
        .bind(session.csrf_token.expose())
        .bind(to_column(session.created_at))
        .bind(to_column(session.last_seen_at))
        .execute(&self.pool)
        .await
        .map_err(repository_error)?;
        Ok(())
    }

    async fn find(&self, token_hash: &TokenHash) -> Result<Option<Session>, RepositoryError> {
        let row: Option<SessionRow> = sqlx::query_as(
            "SELECT token_hash, user_id, csrf_token, created_at, last_seen_at
             FROM sessions WHERE token_hash = ?",
        )
        .bind(token_hash.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(repository_error)?;
        Ok(row.map(Session::from))
    }

    async fn touch(&self, token_hash: &TokenHash, now: Timestamp) -> Result<(), RepositoryError> {
        sqlx::query("UPDATE sessions SET last_seen_at = ? WHERE token_hash = ?")
            .bind(to_column(now))
            .bind(token_hash.as_str())
            .execute(&self.pool)
            .await
            .map_err(repository_error)?;
        Ok(())
    }

    async fn delete(&self, token_hash: &TokenHash) -> Result<(), RepositoryError> {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(token_hash.as_str())
            .execute(&self.pool)
            .await
            .map_err(repository_error)?;
        Ok(())
    }
}
