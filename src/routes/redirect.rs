use crate::{error::AppError, services::links, AppState};
use axum::response::Redirect;
use axum::{
    extract::{Path, State},
    routing::get,
    Router,
};
pub fn router() -> Router<AppState> {
    Router::new().route("/{code}", get(redirect))
}

async fn redirect(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Redirect, AppError> {
    let target_url = links::resolve_and_count(&state.db, &code)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Redirect::to(&target_url))
}
