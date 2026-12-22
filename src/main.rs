mod config;
mod db;
mod error;
mod models;
mod routes;
mod services;

use axum::Router;
use config::Config;
use db::Database;
use std::net::SocketAddr;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub base_url: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let db = Database::connect(&config.database_url).await?;
    let state = AppState {
        db,
        base_url: config.base_url,
    };

    let app = Router::new().merge(routes::router()).with_state(state);
    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    let address: SocketAddr = listener.local_addr()?;

    println!("rustl listening on http://{address}");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install ctrl+c handler")
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    println!("shutting down");
}
