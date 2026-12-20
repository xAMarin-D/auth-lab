use std::time::Duration;

use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use domain::{LoginAttempt, SecretToken};

/// Define cómo se escriben las cookies. Con HTTPS usa el prefijo `__Host-`,
/// que impide que un subdominio las reemplace.
#[derive(Debug, Clone, Copy)]
pub struct CookiePolicy {
    pub secure: bool,
    pub session_lifetime: Duration,
}

impl CookiePolicy {
    pub fn session_token(&self, jar: &CookieJar) -> Option<SecretToken> {
        read(jar, self.session_name())
    }

    pub fn browser_token(&self, jar: &CookieJar) -> Option<SecretToken> {
        read(jar, self.login_name())
    }

    pub fn with_session(&self, jar: CookieJar, token: &SecretToken) -> CookieJar {
        jar.add(self.cookie(self.session_name(), token.expose(), self.session_lifetime))
    }

    pub fn with_browser_token(&self, jar: CookieJar, token: &SecretToken) -> CookieJar {
        jar.add(self.cookie(self.login_name(), token.expose(), LoginAttempt::LIFETIME))
    }

    pub fn without_session(&self, jar: CookieJar) -> CookieJar {
        jar.add(self.cookie(self.session_name(), "", Duration::ZERO))
    }

    pub fn without_browser_token(&self, jar: CookieJar) -> CookieJar {
        jar.add(self.cookie(self.login_name(), "", Duration::ZERO))
    }

    fn session_name(&self) -> &'static str {
        if self.secure {
            "__Host-session"
        } else {
            "session"
        }
    }

    fn login_name(&self) -> &'static str {
        if self.secure { "__Host-login" } else { "login" }
    }

    fn cookie(&self, name: &'static str, value: &str, lifetime: Duration) -> Cookie<'static> {
        let max_age = time::Duration::try_from(lifetime).unwrap_or(time::Duration::MAX);
        Cookie::build((name, value.to_owned()))
            .path("/")
            .http_only(true)
            .secure(self.secure)
            // `Strict` no se enviaría al volver desde el proveedor.
            .same_site(SameSite::Lax)
            .max_age(max_age)
            .build()
    }
}

fn read(jar: &CookieJar, name: &str) -> Option<SecretToken> {
    jar.get(name).map(|cookie| SecretToken::new(cookie.value()))
}
