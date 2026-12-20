use std::time::Duration;

use crate::{SecretToken, Timestamp, TokenHash};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginAttemptError {
    Expired,
    StateMismatch,
}

/// Inicio de sesión en curso, ligado al navegador que lo comenzó.
#[derive(Debug, Clone)]
pub struct LoginAttempt {
    pub browser_hash: TokenHash,
    pub state: SecretToken,
    pub nonce: SecretToken,
    pub pkce_verifier: SecretToken,
    pub expires_at: Timestamp,
}

impl LoginAttempt {
    pub const LIFETIME: Duration = Duration::from_secs(10 * 60);

    pub fn verify(
        &self,
        received_state: &SecretToken,
        now: Timestamp,
    ) -> Result<(), LoginAttemptError> {
        if now >= self.expires_at {
            return Err(LoginAttemptError::Expired);
        }
        if !self.state.matches(received_state) {
            return Err(LoginAttemptError::StateMismatch);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt() -> LoginAttempt {
        LoginAttempt {
            browser_hash: TokenHash::new("hash"),
            state: SecretToken::new("state"),
            nonce: SecretToken::new("nonce"),
            pkce_verifier: SecretToken::new("verifier"),
            expires_at: Timestamp::from_unix_seconds(100),
        }
    }

    #[test]
    fn accepts_the_original_state_before_expiring() {
        let now = Timestamp::from_unix_seconds(99);
        assert_eq!(attempt().verify(&SecretToken::new("state"), now), Ok(()));
    }

    #[test]
    fn rejects_a_different_state() {
        let now = Timestamp::from_unix_seconds(99);
        assert_eq!(
            attempt().verify(&SecretToken::new("otro"), now),
            Err(LoginAttemptError::StateMismatch)
        );
    }

    #[test]
    fn rejects_at_the_exact_expiration_time() {
        let now = Timestamp::from_unix_seconds(100);
        assert_eq!(
            attempt().verify(&SecretToken::new("state"), now),
            Err(LoginAttemptError::Expired)
        );
    }
}
