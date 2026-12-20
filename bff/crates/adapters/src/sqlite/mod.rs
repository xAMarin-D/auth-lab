//! Persistencia en SQLite. Cada repositorio vive en su propio módulo.

mod login_attempts;
mod sessions;
mod users;

use std::path::Path;

use application::ports::RepositoryError;
use domain::Timestamp;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

#[derive(Clone)]
pub struct SqliteStore {
    pool: SqlitePool,
}

impl SqliteStore {
    /// Abre la base, la crea si no existe y aplica las migraciones.
    pub async fn open(path: &Path) -> Result<Self, RepositoryError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePool::connect_with(options)
            .await
            .map_err(repository_error)?;
        sqlx::migrate!()
            .run(&pool)
            .await
            .map_err(repository_error)?;
        Ok(Self { pool })
    }
}

fn repository_error(error: impl std::fmt::Display) -> RepositoryError {
    RepositoryError(error.to_string())
}

/// SQLite solo tiene enteros con signo.
fn to_column(timestamp: Timestamp) -> i64 {
    i64::try_from(timestamp.as_unix_seconds()).unwrap_or(i64::MAX)
}

fn from_column(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(u64::try_from(seconds).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use application::ports::{LoginAttemptRepository, SessionRepository, UserRepository};
    use domain::{
        ExternalIdentity, IdentityProfile, LoginAttempt, SecretToken, Session, TokenHash, User,
        UserId,
    };
    use tempfile::TempDir;

    use super::*;

    async fn store() -> (SqliteStore, TempDir) {
        let directory = tempfile::tempdir().unwrap();
        let store = SqliteStore::open(&directory.path().join("test.db"))
            .await
            .unwrap();
        (store, directory)
    }

    fn user(id: &str, email: &str) -> User {
        User {
            id: UserId::new(id),
            profile: IdentityProfile {
                identity: ExternalIdentity {
                    issuer: "https://idp.test".into(),
                    subject: "123".into(),
                },
                email: Some(email.into()),
                display_name: None,
            },
        }
    }

    fn attempt(hash: &str, expires_at: u64) -> LoginAttempt {
        LoginAttempt {
            browser_hash: TokenHash::new(hash),
            state: SecretToken::new("state"),
            nonce: SecretToken::new("nonce"),
            pkce_verifier: SecretToken::new("verifier"),
            expires_at: Timestamp::from_unix_seconds(expires_at),
        }
    }

    #[tokio::test]
    async fn upsert_updates_the_profile_and_keeps_the_original_id() {
        let (store, _directory) = store().await;
        store.upsert(user("original", "viejo@test")).await.unwrap();

        let saved = store.upsert(user("otro", "nuevo@test")).await.unwrap();

        assert_eq!(saved, user("original", "nuevo@test"));
    }

    #[tokio::test]
    async fn login_attempt_can_be_taken_only_once() {
        let (store, _directory) = store().await;
        let hash = TokenHash::new("hash");
        LoginAttemptRepository::save(&store, &attempt("hash", 1_000))
            .await
            .unwrap();

        assert!(store.take(&hash).await.unwrap().is_some());
        assert!(store.take(&hash).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn saving_an_attempt_purges_the_expired_ones() {
        let (store, _directory) = store().await;
        LoginAttemptRepository::save(&store, &attempt("viejo", 1_000))
            .await
            .unwrap();
        LoginAttemptRepository::save(&store, &attempt("nuevo", 5_000))
            .await
            .unwrap();

        assert!(
            store
                .take(&TokenHash::new("viejo"))
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            store
                .take(&TokenHash::new("nuevo"))
                .await
                .unwrap()
                .is_some()
        );
    }

    #[tokio::test]
    async fn touch_does_not_revive_a_deleted_session() {
        let (store, _directory) = store().await;
        let owner = store.upsert(user("id", "ana@test")).await.unwrap();
        let now = Timestamp::from_unix_seconds(10);
        let session = Session {
            token_hash: TokenHash::new("hash"),
            user_id: owner.id,
            csrf_token: SecretToken::new("csrf"),
            created_at: now,
            last_seen_at: now,
        };
        SessionRepository::save(&store, &session).await.unwrap();
        store.delete(&session.token_hash).await.unwrap();

        store.touch(&session.token_hash, now).await.unwrap();

        let found = SessionRepository::find(&store, &session.token_hash).await;
        assert!(found.unwrap().is_none());
    }
}
