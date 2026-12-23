use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};

use crate::{
    error::AppError,
    models::{CreateLink, CreatedLink, LinkDetails},
    services::links,
    AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/links", post(create))
        .route("/api/links/{code}", get(details).delete(remove))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateLink>,
) -> Result<(StatusCode, Json<CreatedLink>), AppError> {
    let target_url = links::validate_url(&payload.url)?;
    let (code, expires_at) = links::create(
        &state.db,
        &target_url,
        payload.code.as_deref(),
        payload.expires_at.as_deref(),
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(CreatedLink {
            short_url: format!("{}/{code}", state.base_url),
            code,
            target_url,
            expires_at,
        }),
    ))
}

async fn details(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<LinkDetails>, AppError> {
    let record = links::find(&state.db, &code)
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(LinkDetails {
        short_url: format!("{}/{}", state.base_url, record.code),
        code: record.code,
        target_url: record.target_url,
        clicks: record.clicks,
        expires_at: record.expires_at,
        created_at: record.created_at,
    }))
}

async fn remove(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<StatusCode, AppError> {
    let deleted = links::delete(&state.db, &code).await?;

    if !deleted {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}
