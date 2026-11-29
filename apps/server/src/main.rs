mod buyer;
mod dashboard;
mod providers;
mod seller;
mod telegram;
mod tick;
mod waitlist;

use axum::{
    Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use dealbot_platform::{Config, database};
use sqlx::SqlitePool;
use tracing_subscriber::EnvFilter;

/// Shared by every route. Cheap to clone (pool and client are reference-counted).
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub telegram: Option<telegram::Telegram>,
    pub seller_telegram_id: Option<i64>,
    pub writer: Option<providers::writer::Writer>,
    pub jev: Option<providers::jev::Jev>,
    pub pinecone: Option<providers::pinecone::Pinecone>,
    pub tick_token: Option<String>,
    pub dashboard_token: Option<String>,
    /// "Something changed" pings for open dashboards (SSE).
    pub events: tokio::sync::broadcast::Sender<()>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("openapi") {
        use utoipa::OpenApi;
        println!("{}", dashboard::ApiDoc::openapi().to_pretty_json()?);
        return Ok(());
    }
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();
    let config = Config::from_env()?;
    let state = AppState {
        db: database::open(&config.database_path).await?,
        telegram: config
            .telegram
            .as_ref()
            .map(telegram::Telegram::new)
            .transpose()?,
        seller_telegram_id: config.seller_telegram_id,
        writer: config
            .openai_base
            .as_deref()
            .map(providers::writer::Writer::new)
            .transpose()?,
        jev: config
            .typesafe_base
            .as_deref()
            .map(providers::jev::Jev::new)
            .transpose()?,
        pinecone: config
            .pinecone_base
            .as_deref()
            .map(providers::pinecone::Pinecone::new)
            .transpose()?,
        tick_token: config.tick_token.clone(),
        dashboard_token: config.dashboard_token.clone(),
        events: tokio::sync::broadcast::channel(16).0,
    };
    if state.telegram.is_none() {
        tracing::warn!("Telegram is not configured: /webhook/telegram answers 404");
    }
    let listener = tokio::net::TcpListener::bind(config.listen).await?;
    tracing::info!(listen = %config.listen, database = %config.database_path.display(), "dealbot listening");
    axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

fn router(state: AppState) -> Router {
    Router::new()
        .route("/health/live", get(|| async { "ok" }))
        .route("/health/ready", get(ready))
        .route("/webhook/telegram", post(telegram::webhook))
        .route("/tick", post(tick::route))
        .route(
            "/",
            get(|| async { axum::response::Redirect::to("/dashboard/") }),
        )
        .route("/dashboard", get(dashboard::web))
        .route("/dashboard/", get(dashboard::web))
        .route("/dashboard/{*path}", get(dashboard::web))
        .merge(dashboard::api(state.clone()))
        .with_state(state)
}

async fn ready(State(state): State<AppState>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&state.db).await {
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
