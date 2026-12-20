use application::ports::{RepositoryError, UserRepository};
use async_trait::async_trait;
use domain::{ExternalIdentity, IdentityProfile, User, UserId};
use sqlx::FromRow;

use super::{SqliteStore, repository_error};

#[derive(FromRow)]
struct UserRow {
    id: String,
    issuer: String,
    subject: String,
    email: Option<String>,
    display_name: Option<String>,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        Self {
            id: UserId::new(row.id),
            profile: IdentityProfile {
                identity: ExternalIdentity {
                    issuer: row.issuer,
                    subject: row.subject,
                },
                email: row.email,
                display_name: row.display_name,
            },
        }
    }
}

#[async_trait]
impl UserRepository for SqliteStore {
    async fn upsert(&self, candidate: User) -> Result<User, RepositoryError> {
        let row: UserRow = sqlx::query_as(
            "INSERT INTO users (id, issuer, subject, email, display_name)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT (issuer, subject) DO UPDATE
             SET email = excluded.email, display_name = excluded.display_name
             RETURNING id, issuer, subject, email, display_name",
        )
        .bind(candidate.id.as_str())
        .bind(&candidate.profile.identity.issuer)
        .bind(&candidate.profile.identity.subject)
        .bind(&candidate.profile.email)
        .bind(&candidate.profile.display_name)
        .fetch_one(&self.pool)
        .await
        .map_err(repository_error)?;
        Ok(row.into())
    }

    async fn find(&self, id: &UserId) -> Result<Option<User>, RepositoryError> {
        let row: Option<UserRow> = sqlx::query_as(
            "SELECT id, issuer, subject, email, display_name FROM users WHERE id = ?",
        )
        .bind(id.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(repository_error)?;
        Ok(row.map(User::from))
    }
}
