use anyhow::{Context, Result};
use server::{Config, build_router};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    load_dotenv()?;
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = Config::from_env().context("configuración inválida; revisa el archivo .env")?;
    let router = build_router(&config).await?;
    let listener = TcpListener::bind(config.bind_address)
        .await
        .with_context(|| format!("no se pudo escuchar en {}", config.bind_address))?;

    tracing::info!("BFF listo en {}", config.public_url.join(""));
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_requested())
        .await
        .context("el servidor se detuvo con un error")
}

/// El archivo `.env` es opcional, pero si existe debe ser válido.
fn load_dotenv() -> Result<()> {
    match dotenvy::dotenv() {
        Err(error) if !error.not_found() => Err(error).context("el archivo .env no es válido"),
        _ => Ok(()),
    }
}

async fn shutdown_requested() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "no se pudo escuchar Ctrl+C");
    }
}
