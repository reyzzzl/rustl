use crate::{
    error::AppError,
    services::links::{self, ResolveResult},
    AppState,
};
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
    match links::resolve_and_count(&state.db, &code).await? {
        ResolveResult::Found(target_url) => Ok(Redirect::to(&target_url)),
        ResolveResult::Expired => Err(AppError::Gone),
        ResolveResult::NotFound => Err(AppError::NotFound),
    }
}
