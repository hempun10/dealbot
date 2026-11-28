use axum::{Router, extract::State, http::StatusCode, routing::get};
use dealbot_platform::{Config, database};
use sqlx::SqlitePool;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
    let config = Config::from_env()?;
    let db = database::open(&config.database_path).await?;
    let listener = tokio::net::TcpListener::bind(config.listen).await?;
    tracing::info!(listen = %config.listen, database = %config.database_path.display(), "dealbot listening");
    axum::serve(listener, router(db))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

fn router(db: SqlitePool) -> Router {
    Router::new()
        .route("/health/live", get(|| async { "ok" }))
        .route("/health/ready", get(ready))
        .with_state(db)
}

async fn ready(State(db): State<SqlitePool>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&db).await {
        Ok(_) => StatusCode::OK,
        Err(error) => {
            tracing::error!(%error, "database not ready");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

/// Ctrl-C locally, SIGTERM when the Sprite runtime stops the service.
async fn shutdown() {
    let terminate = async {
        let mut signal = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("SIGTERM handler");
        signal.recv().await;
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        () = terminate => {}
    }
}
