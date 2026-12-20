use std::fmt;

use subtle::ConstantTimeEq;

/// Valor secreto. Su `Debug` no lo revela, para que no termine en los logs.
#[derive(Clone)]
pub struct SecretToken(String);

impl SecretToken {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Entrega el valor en claro. El nombre hace visible cada uso en revisión.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Compara en tiempo constante para no filtrar información por el reloj.
    pub fn matches(&self, other: &Self) -> bool {
        self.0.as_bytes().ct_eq(other.0.as_bytes()).into()
    }
}

impl fmt::Debug for SecretToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretToken(***)")
    }
}

/// Hash de un token de cookie. Es lo único que se guarda de él: quien robe
/// la base de datos no obtiene cookies utilizables.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TokenHash(String);

impl TokenHash {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_never_reveals_the_secret() {
        let token = SecretToken::new("super-secreto");
        assert!(!format!("{token:?}").contains("super-secreto"));
    }

    #[test]
    fn matches_only_identical_values() {
        let token = SecretToken::new("abc");
        assert!(token.matches(&SecretToken::new("abc")));
        assert!(!token.matches(&SecretToken::new("abd")));
        assert!(!token.matches(&SecretToken::new("abcd")));
    }
}
