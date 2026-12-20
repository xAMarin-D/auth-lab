//! Reloj del sistema y tokens criptográficos.

use std::time::{SystemTime, UNIX_EPOCH};

use application::ports::{Clock, TokenService};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use domain::{SecretToken, Timestamp, TokenHash};
use sha2::{Digest, Sha256};

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("el reloj del sistema es anterior a 1970");
        Timestamp::from_unix_seconds(elapsed.as_secs())
    }
}

pub struct CryptoTokenService;

impl TokenService for CryptoTokenService {
    fn generate(&self) -> SecretToken {
        let mut bytes = [0_u8; 32];
        // Sin aleatoriedad segura no hay forma segura de continuar.
        getrandom::fill(&mut bytes).expect("el sistema no entregó bytes aleatorios");
        SecretToken::new(URL_SAFE_NO_PAD.encode(bytes))
    }

    /// Basta SHA-256 porque los tokens tienen 256 bits aleatorios. Para una
    /// contraseña elegida por una persona haría falta Argon2id.
    fn hash(&self, token: &SecretToken) -> TokenHash {
        TokenHash::new(URL_SAFE_NO_PAD.encode(Sha256::digest(token.expose())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_tokens_are_unique_and_valid_pkce_verifiers() {
        let first = CryptoTokenService.generate();
        let second = CryptoTokenService.generate();

        assert!(!first.matches(&second));
        assert!((43..=128).contains(&first.expose().len()));
    }

    #[test]
    fn hash_is_stable_and_hides_the_token() {
        let token = SecretToken::new("token");
        let hash = CryptoTokenService.hash(&token);

        assert_eq!(hash, CryptoTokenService.hash(&token));
        assert!(!hash.as_str().contains("token"));
    }
}
