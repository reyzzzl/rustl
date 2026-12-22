use crate::{
    db::Database,
    error::AppError::{self, NotFound},
};
use nanoid::nanoid;
use sqlx::FromRow;
use url::Url;

#[derive(FromRow)]
pub struct LinkRecord {
    pub code: String,
    pub target_url: String,
    pub clicks: i64,
    pub created_at: String,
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
pub async fn create(db: &Database, target_url: &str) -> Result<String, AppError> {
    for _ in 0..3 {
        let code = nanoid!(8);
        let result = sqlx::query("insert or ignore into links (code, target_url) VALUES (?, ?)")
            .bind(&code)
            .bind(target_url)
            .execute(db.pool())
            .await?;
        if result.rows_affected() == 1 {
            return Ok(code);
        }
    }

    Err(NotFound)
}

pub async fn find(db: &Database, code: &str) -> Result<Option<LinkRecord>, AppError> {
    let record = sqlx::query_as::<_, LinkRecord>(
        "SELECT code, target_url, clicks, created_at FROM links WHERE code = ?",
    )
    .bind(code)
    .fetch_optional(db.pool())
    .await?;

    Ok(record)
}

pub async fn resolve_and_count(db: &Database, code: &str) -> Result<Option<String>, AppError> {
    let target_url = sqlx::query_scalar::<_, String>(
        "UPDATE links
        SET clicks = clicks + 1
        WHERE code = ?
        RETURNING target_url",
    )
    .bind(code)
    .fetch_optional(db.pool())
    .await?;

    Ok(target_url)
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
