//! Prueba los casos de uso con adaptadores en memoria: sin red ni base de datos.
#![allow(clippy::unwrap_used)]

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use application::{
    AuthError, BeginLogin, CompleteLogin, GetCurrentUser, LoginCallback, LoginStarted, Logout,
    SessionAuthenticator,
    ports::{
        Clock, IdentityProvider, IdentityProviderError, LoginAttemptRepository, RepositoryError,
        SessionRepository, TokenService, UserRepository,
    },
};
use async_trait::async_trait;
use domain::{
    ExternalIdentity, IdentityProfile, LoginAttempt, SecretToken, Session, SessionPolicy,
    Timestamp, TokenHash, User, UserId,
};

const VALID_CODE: &str = "codigo-valido";

#[derive(Default)]
struct FakeWorld {
    now: AtomicU64,
    next_token: AtomicU64,
    attempts: Mutex<HashMap<TokenHash, LoginAttempt>>,
    users: Mutex<Vec<User>>,
    sessions: Mutex<HashMap<TokenHash, Session>>,
}

impl Clock for FakeWorld {
    fn now(&self) -> Timestamp {
        Timestamp::from_unix_seconds(self.now.load(Ordering::SeqCst))
    }
}

impl TokenService for FakeWorld {
    fn generate(&self) -> SecretToken {
        let number = self.next_token.fetch_add(1, Ordering::SeqCst);
        SecretToken::new(format!("token-{number}"))
    }

    fn hash(&self, token: &SecretToken) -> TokenHash {
        TokenHash::new(format!("hash({})", token.expose()))
    }
}

#[async_trait]
impl IdentityProvider for FakeWorld {
    fn authorization_url(&self, attempt: &LoginAttempt) -> Result<String, IdentityProviderError> {
        Ok(format!(
            "https://idp.test/authorize?state={}",
            attempt.state.expose()
        ))
    }

    async fn authenticate(
        &self,
        code: &SecretToken,
        _attempt: &LoginAttempt,
    ) -> Result<IdentityProfile, IdentityProviderError> {
        if code.expose() != VALID_CODE {
            return Err(IdentityProviderError::Rejected("código inválido".into()));
        }
        Ok(IdentityProfile {
            identity: ExternalIdentity {
                issuer: "https://idp.test".into(),
                subject: "123".into(),
            },
            email: Some("ana@example.com".into()),
            display_name: Some("Ana".into()),
        })
    }
}

#[async_trait]
impl LoginAttemptRepository for FakeWorld {
    async fn save(&self, attempt: &LoginAttempt) -> Result<(), RepositoryError> {
        let mut attempts = self.attempts.lock().unwrap();
        attempts.insert(attempt.browser_hash.clone(), attempt.clone());
        Ok(())
    }

    async fn take(&self, hash: &TokenHash) -> Result<Option<LoginAttempt>, RepositoryError> {
        Ok(self.attempts.lock().unwrap().remove(hash))
    }
}

#[async_trait]
impl UserRepository for FakeWorld {
    async fn upsert(&self, candidate: User) -> Result<User, RepositoryError> {
        let mut users = self.users.lock().unwrap();
        let existing = users
            .iter_mut()
            .find(|user| user.profile.identity == candidate.profile.identity);
        if let Some(user) = existing {
            user.profile = candidate.profile;
            return Ok(user.clone());
        }
        users.push(candidate.clone());
        Ok(candidate)
    }

    async fn find(&self, id: &UserId) -> Result<Option<User>, RepositoryError> {
        let users = self.users.lock().unwrap();
        Ok(users.iter().find(|user| &user.id == id).cloned())
    }
}

#[async_trait]
impl SessionRepository for FakeWorld {
    async fn save(&self, session: &Session) -> Result<(), RepositoryError> {
        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(session.token_hash.clone(), session.clone());
        Ok(())
    }

    async fn find(&self, hash: &TokenHash) -> Result<Option<Session>, RepositoryError> {
        Ok(self.sessions.lock().unwrap().get(hash).cloned())
    }

    async fn touch(&self, hash: &TokenHash, now: Timestamp) -> Result<(), RepositoryError> {
        if let Some(session) = self.sessions.lock().unwrap().get_mut(hash) {
            session.last_seen_at = now;
        }
        Ok(())
    }

    async fn delete(&self, hash: &TokenHash) -> Result<(), RepositoryError> {
        self.sessions.lock().unwrap().remove(hash);
        Ok(())
    }
}

struct TestApp {
    world: Arc<FakeWorld>,
    begin_login: BeginLogin,
    complete_login: CompleteLogin,
    get_current_user: GetCurrentUser,
    logout: Logout,
}

impl TestApp {
    fn new() -> Self {
        let world = Arc::new(FakeWorld::default());
        let authenticator = Arc::new(SessionAuthenticator {
            sessions: world.clone(),
            tokens: world.clone(),
            clock: world.clone(),
            policy: SessionPolicy::default(),
        });
        Self {
            begin_login: BeginLogin {
                provider: world.clone(),
                attempts: world.clone(),
                tokens: world.clone(),
                clock: world.clone(),
            },
            complete_login: CompleteLogin {
                provider: world.clone(),
                attempts: world.clone(),
                users: world.clone(),
                sessions: world.clone(),
                tokens: world.clone(),
                clock: world.clone(),
            },
            get_current_user: GetCurrentUser {
                authenticator: authenticator.clone(),
                users: world.clone(),
            },
            logout: Logout { authenticator },
            world,
        }
    }

    async fn log_in(&self) -> SecretToken {
        let started = self.begin_login.execute().await.unwrap();
        let callback = callback_for(&started, VALID_CODE);
        self.complete_login.execute(callback).await.unwrap()
    }

    fn advance(&self, seconds: u64) {
        self.world.now.fetch_add(seconds, Ordering::SeqCst);
    }
}

fn callback_for(started: &LoginStarted, code: &str) -> LoginCallback {
    let (_, state) = started.authorization_url.split_once("state=").unwrap();
    LoginCallback {
        browser_token: started.browser_token.clone(),
        state: SecretToken::new(state),
        code: SecretToken::new(code),
    }
}

#[tokio::test]
async fn complete_login_opens_a_session_for_the_user() {
    let app = TestApp::new();
    let token = app.log_in().await;

    let current = app.get_current_user.execute(&token).await.unwrap();

    assert_eq!(current.user.profile.display_name.as_deref(), Some("Ana"));
}

#[tokio::test]
async fn repeated_logins_reuse_the_user_but_not_the_session() {
    let app = TestApp::new();
    let first = app.log_in().await;
    let second = app.log_in().await;

    assert!(!first.matches(&second));
    assert_eq!(app.world.users.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn attack_replaying_a_callback_is_rejected() {
    let app = TestApp::new();
    let started = app.begin_login.execute().await.unwrap();
    let first = callback_for(&started, VALID_CODE);
    app.complete_login.execute(first).await.unwrap();

    let replay = callback_for(&started, VALID_CODE);
    let result = app.complete_login.execute(replay).await;

    assert!(matches!(result, Err(AuthError::InvalidLoginAttempt)));
}

#[tokio::test]
async fn attack_with_a_forged_state_is_rejected() {
    let app = TestApp::new();
    let started = app.begin_login.execute().await.unwrap();
    let mut callback = callback_for(&started, VALID_CODE);
    callback.state = SecretToken::new("falso");

    let result = app.complete_login.execute(callback).await;

    assert!(matches!(result, Err(AuthError::InvalidLoginAttempt)));
}

#[tokio::test]
async fn attack_finishing_the_login_in_another_browser_is_rejected() {
    let app = TestApp::new();
    let attacker = app.begin_login.execute().await.unwrap();
    let victim = app.begin_login.execute().await.unwrap();
    let mut callback = callback_for(&attacker, VALID_CODE);
    callback.browser_token = victim.browser_token;

    let result = app.complete_login.execute(callback).await;

    assert!(matches!(result, Err(AuthError::InvalidLoginAttempt)));
}

#[tokio::test]
async fn expired_login_attempt_is_rejected() {
    let app = TestApp::new();
    let started = app.begin_login.execute().await.unwrap();
    app.advance(LoginAttempt::LIFETIME.as_secs());

    let callback = callback_for(&started, VALID_CODE);
    let result = app.complete_login.execute(callback).await;

    assert!(matches!(result, Err(AuthError::InvalidLoginAttempt)));
}

#[tokio::test]
async fn provider_rejection_does_not_open_a_session() {
    let app = TestApp::new();
    let started = app.begin_login.execute().await.unwrap();

    let callback = callback_for(&started, "codigo-invalido");
    let result = app.complete_login.execute(callback).await;

    assert!(matches!(
        result,
        Err(AuthError::IdentityProvider(
            IdentityProviderError::Rejected(_)
        ))
    ));
    assert!(app.world.sessions.lock().unwrap().is_empty());
}

#[tokio::test]
async fn idle_session_expires_and_is_deleted() {
    let app = TestApp::new();
    let token = app.log_in().await;
    app.advance(SessionPolicy::default().idle_timeout.as_secs());

    let result = app.get_current_user.execute(&token).await;

    assert!(matches!(result, Err(AuthError::Unauthenticated)));
    assert!(app.world.sessions.lock().unwrap().is_empty());
}

#[tokio::test]
async fn activity_keeps_the_session_alive() {
    let app = TestApp::new();
    let token = app.log_in().await;
    let almost_idle = SessionPolicy::default().idle_timeout.as_secs() - 1;

    for _ in 0..3 {
        app.advance(almost_idle);
        app.get_current_user.execute(&token).await.unwrap();
    }
}

#[tokio::test]
async fn logout_invalidates_the_session_on_the_server() {
    let app = TestApp::new();
    let token = app.log_in().await;
    let current = app.get_current_user.execute(&token).await.unwrap();

    app.logout
        .execute(&token, &current.csrf_token)
        .await
        .unwrap();

    let result = app.get_current_user.execute(&token).await;
    assert!(matches!(result, Err(AuthError::Unauthenticated)));
}

#[tokio::test]
async fn attack_logout_without_the_csrf_token_is_rejected() {
    let app = TestApp::new();
    let token = app.log_in().await;

    let result = app.logout.execute(&token, &SecretToken::new("falso")).await;

    assert!(matches!(result, Err(AuthError::InvalidCsrfToken)));
    assert!(app.get_current_user.execute(&token).await.is_ok());
}
