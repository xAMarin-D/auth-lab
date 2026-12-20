use std::{net::SocketAddr, path::PathBuf};

use anyhow::{Context, Result, bail};
use domain::SecretToken;
use url::{Host, Url};

/// Origen desde el que los navegadores acceden al BFF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicUrl {
    origin: String,
    secure: bool,
}

impl PublicUrl {
    /// Exige HTTPS, salvo en la propia máquina.
    pub fn parse(value: &str) -> Result<Self> {
        let url = Url::parse(value).context("PUBLIC_URL no es una URL válida")?;
        let secure = url.scheme() == "https";
        let is_local = url.scheme() == "http" && url.host() == Some(Host::Domain("localhost"));
        if !secure && !is_local {
            bail!("PUBLIC_URL debe usar https, excepto en http://localhost");
        }
        Ok(Self {
            origin: url.origin().ascii_serialization(),
            secure,
        })
    }

    pub fn join(&self, path: &str) -> String {
        format!("{}{path}", self.origin)
    }

    pub fn is_secure(&self) -> bool {
        self.secure
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub public_url: PublicUrl,
    pub bind_address: SocketAddr,
    pub database_path: PathBuf,
    pub web_dir: Option<PathBuf>,
    pub oidc_issuer: String,
    pub oidc_client_id: String,
    pub oidc_client_secret: SecretToken,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let optional = |name: &str| lookup(name).filter(|value| !value.trim().is_empty());
        let required = |name: &str| optional(name).with_context(|| format!("falta {name}"));
        let or_default =
            |name: &str, default: &str| optional(name).unwrap_or_else(|| default.to_owned());

        Ok(Self {
            public_url: PublicUrl::parse(&or_default("PUBLIC_URL", "http://localhost:3000"))?,
            bind_address: or_default("BIND_ADDRESS", "127.0.0.1:3000")
                .parse()
                .context("BIND_ADDRESS no es válida")?,
            database_path: or_default("DATABASE_PATH", "auth-lab.db").into(),
            web_dir: optional("WEB_DIR").map(PathBuf::from),
            oidc_issuer: or_default("OIDC_ISSUER", "https://accounts.google.com"),
            oidc_client_id: required("OIDC_CLIENT_ID")?,
            oidc_client_secret: SecretToken::new(required("OIDC_CLIENT_SECRET")?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_http_is_allowed_only_on_localhost() {
        assert!(
            !PublicUrl::parse("http://localhost:3000")
                .unwrap()
                .is_secure()
        );
        assert!(PublicUrl::parse("https://app.example").unwrap().is_secure());
        assert!(PublicUrl::parse("http://app.example").is_err());
        assert!(PublicUrl::parse("http://localhost.example").is_err());
    }

    #[test]
    fn an_empty_secret_counts_as_missing() {
        let error = Config::from_lookup(|name| match name {
            "OIDC_CLIENT_ID" => Some("id".into()),
            "OIDC_CLIENT_SECRET" => Some(String::new()),
            _ => None,
        })
        .unwrap_err();

        assert!(error.to_string().contains("OIDC_CLIENT_SECRET"));
    }
}
