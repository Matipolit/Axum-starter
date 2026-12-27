use axum::{http::StatusCode, routing::get, Router};
use dotenvy::dotenv;
{%- if use_sqlite %}
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    SqlitePool,
};
{%- endif %}
use std::env;
use std::net::SocketAddr;
{%- if use_sqlite %}
use std::str::FromStr;
use std::time::Duration;
{%- endif %}
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod error;
mod handlers;
mod state;

use error::AppError;
use handlers::hello_handler;
use state::AppState;
{%- if use_sqlite %}

async fn init_db(db_url: &str) -> Result<SqlitePool, Box<dyn std::error::Error>> {
    let connect_options = SqliteConnectOptions::from_str(db_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .connect_with(connect_options)
        .await?;

    sqlx::migrate!().run(&pool).await?;

    Ok(pool)
}
{%- endif %}

fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(hello_handler))
        .fallback(|| async { AppError::new(StatusCode::NOT_FOUND, "Not Found") })
        .with_state(state)
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    tracing::info!("Shutdown signal received, starting graceful shutdown");
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

{% if use_sqlite -%}
    let db = match env::var("DATABASE_URL") {
        Ok(db_url) if !db_url.trim().is_empty() => {
            tracing::info!("Connecting to SQLite database");
            Some(init_db(&db_url).await.expect("Failed to initialize database"))
        }
        _ => {
            tracing::info!("DATABASE_URL not set; running without a database");
            None
        }
    };

    let state = AppState { db: db.clone() };
{%- else -%}
    let state = AppState::default();
{%- endif %}
    let app = build_router(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
{%- if use_sqlite %}

    if let Some(pool) = db {
        pool.close().await;
    }
{%- endif %}
}
