mod links;
mod redirect;
use crate::AppState;
use axum::{routing::get, Router};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(health))
        .merge(links::router())
        .merge(redirect::router())
}

async fn health() -> &'static str {
    "rustrl is up"
}
