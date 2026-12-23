use crate::{db::Database, error::AppError};
use nanoid::nanoid;
use sqlx::{error::DatabaseError, FromRow};
use time::{format_description::well_known::Rfc3339, OffsetDateTime, UtcOffset};
use url::Url;

#[derive(FromRow)]
pub struct LinkRecord {
    pub code: String,
    pub target_url: String,
    pub clicks: i64,
    pub expires_at: Option<String>,
    pub created_at: String,
}
pub enum ResolveResult {
    Found(String),
    Expired,
    NotFound,
}
pub fn validate_url(input: &str) -> Result<String, AppError> {
    let input = input.trim();
    if input.is_empty() || input.len() > 2_048 {
        return Err(AppError::BadRequest(
            "url must be between 1 and 2048 characters",
        ));
    }

    let parsed =
        Url::parse(input).map_err(|_| AppError::BadRequest("provide a valid absolute url"))?;

    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(AppError::BadRequest("only http and https urls are allowed"));
    }

    Ok(parsed.to_string())
}
pub fn validate_code(input: &str) -> Result<String, AppError> {
    let code = input.trim();
    if code.len() < 3 || code.len() > 32 {
        return Err(AppError::BadRequest("code must be between 3 and 32 char"));
    }
    if !code
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '-')
    {
        return Err(AppError::BadRequest(
            "code may contain only letters, digits, '-' and '_'",
        ));
    }
    if matches!(code, "api" | "health") {
        return Err(AppError::Conflict("code is reserved"));
    }
    Ok(code.to_owned())
}

pub fn validate_expires_at(input: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(input) = input.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let parsed = OffsetDateTime::parse(input, &Rfc3339)
        .map_err(|_| AppError::BadRequest("expires_at muse be an rfc3339 timestamp"))?
        .to_offset(UtcOffset::UTC);
    if parsed <= OffsetDateTime::now_utc() {
        return Err(AppError::BadRequest("expires_at must be in the future"));
    }
    parsed
        .format(&Rfc3339)
        .map(Some)
        .map_err(|_| AppError::Internal("could not format expires_at"))
}
pub async fn create(
    db: &Database,
    target_url: &str,
    costum_code: Option<&str>,
    expires_at: Option<&str>,
) -> Result<(String, Option<String>), AppError> {
    let expires_at = validate_expires_at(expires_at)?;
    if let Some(costum_code) = costum_code {
        let code = validate_code(costum_code)?;
        sqlx::query("INSERT INTO links (code, target_url, expires_at) VALUES (?, ?, ?)")
            .bind(&code)
            .bind(target_url)
            .bind(&expires_at)
            .execute(db.pool())
            .await
            .map_err(|err| match &err {
                sqlx::Error::Database(db_err) if db_err.is_unique_violation() => {
                    AppError::Conflict("code already in use")
                }
                _ => AppError::Database(err),
            })?;
        return Ok((code, expires_at));
    }
    for _ in 0..3 {
        let code = nanoid!(8);
        let result = sqlx::query(
            "INSERT OR IGNORE INTO links (code, target_url, expires_at) VALUES (?, ?, ?)",
        )
        .bind(&code)
        .bind(target_url)
        .bind(&expires_at)
        .execute(db.pool())
        .await?;
        if result.rows_affected() == 1 {
            return Ok((code, expires_at));
        }
    }
    Err(AppError::Internal("could not generate a unique code"))
}
pub async fn find(db: &Database, code: &str) -> Result<Option<LinkRecord>, AppError> {
    let record = sqlx::query_as::<_, LinkRecord>(
        "SELECT code, target_url, clicks, expires_at, created_at FROM links WHERE code = ?"
    ),
    .bind(code)
        .fetch_optional(db.pool())
        .await?;
    Ok(record)
}
pub async fn resolve_and_count(db: &Database, code: &str) -> Result<ResolveResult, AppError> {
    let target_url = sqlx::query_scalar::<_, String>(
        "UPDATE links
        SET clicks = clicks + 1
        WHERE code = ?
        AND (expires_at IS NULL OR julianday(expires_at) > julianday('now'))
        RETURNING target_url",
    )
    .bind(code)
    .fetch_optional(db.pool())
    .await?;

    if let Some(target_url) = target_url {
        return Ok(ResolveResult::Found(target_url));
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM links WHERE code = ?)")
        .bind(code)
        .fetch_one(db.pool())
        .await?;

    Ok(if exists {
        ResolveResult::Expired
    } else {
        ResolveResult::NotFound
    })
}
pub async fn delete(db: &Database, code: &str) -> Result<bool, AppError> {
    let result = sqlx::query("DELETE FROM links WHERE code = ?")
        .bind(code)
        .execute(db.pool())
        .await?;

    Ok(result.rows_affected() > 0)
}

#[cfg(test)]
mod test {
    use super::validate_url;

    #[test]
    fn accepts_http_and_https_urls() {
        assert!(validate_url("https://example.com/docs").is_ok());
        assert!(validate_url("http://localhost:8080").is_ok());
    }
    #[test]
    fn rejects_relative_urls() {
        assert!(validate_url("/docs").is_err());
        assert!(validate_url("example.com").is_err());
    }
    #[test]
    fn rejects_unsupported_schemes() {
        assert!(validate_url("javascript:alert(1)").is_err());
        assert!(validate_url("file:///etc/passwd").is_err());
    }
    #[test]
    fn reject_empty_and_oversized_input() {
        assert!(validate_url(" ").is_err());
        assert!(validate_url(&"a".repeat(2_049)).is_err());
    }
}
