use std::time::Duration;

use crate::{SecretToken, Timestamp, TokenHash, UserId};

#[derive(Debug, Clone, Copy)]
pub struct SessionPolicy {
    /// Tiempo máximo sin actividad.
    pub idle_timeout: Duration,
    /// Duración máxima, aunque haya actividad.
    pub absolute_timeout: Duration,
}

impl Default for SessionPolicy {
    fn default() -> Self {
        Self {
            idle_timeout: Duration::from_secs(30 * 60),
            absolute_timeout: Duration::from_secs(8 * 60 * 60),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Session {
    pub token_hash: TokenHash,
    pub user_id: UserId,
    pub csrf_token: SecretToken,
    pub created_at: Timestamp,
    pub last_seen_at: Timestamp,
}

impl Session {
    pub fn is_active(&self, now: Timestamp, policy: &SessionPolicy) -> bool {
        now < self.last_seen_at.plus(policy.idle_timeout)
            && now < self.created_at.plus(policy.absolute_timeout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POLICY: SessionPolicy = SessionPolicy {
        idle_timeout: Duration::from_secs(10),
        absolute_timeout: Duration::from_secs(100),
    };

    fn session(last_seen_at: u64) -> Session {
        Session {
            token_hash: TokenHash::new("hash"),
            user_id: UserId::new("user"),
            csrf_token: SecretToken::new("csrf"),
            created_at: Timestamp::from_unix_seconds(0),
            last_seen_at: Timestamp::from_unix_seconds(last_seen_at),
        }
    }

    #[test]
    fn expires_after_inactivity() {
        assert!(session(0).is_active(Timestamp::from_unix_seconds(9), &POLICY));
        assert!(!session(0).is_active(Timestamp::from_unix_seconds(10), &POLICY));
    }

    #[test]
    fn activity_cannot_extend_the_absolute_limit() {
        assert!(session(95).is_active(Timestamp::from_unix_seconds(99), &POLICY));
        assert!(!session(95).is_active(Timestamp::from_unix_seconds(100), &POLICY));
    }
}
