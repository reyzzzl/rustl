use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool,
};
use std::str::FromStr;
#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}
impl Database {
    pub async fn connect(database_url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let options = SqliteConnectOptions::from_str(database_url)?.create_if_missing(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS links(
            code     TEXT PRIMARY KEY,
            target_url   TEXT NOT NULL,
            expires_at   TEXT,
            clicks   INTEGER NOT NULL DEFAULT 0 CHECK (clicks >= 0),
            created_at   TEXT NOT NULL DEFAULT(
            strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
            )
            )
            "#,
        )
        .execute(&pool)
        .await?;

        Ok(Self { pool })
    }
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}
