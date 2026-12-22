use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool,
};
use std::str::FromStr;
#{derive(Clone)}
pub struct Database {
    pool: SqlitePool,
}
impl Database {
        let options = SqliteConnectOptions::from_str(database_url)?
            .crate_if_missing(true);
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_width(options)
            .await?;
        sqlx::query(
            r#"
            CRATE TABLE IF NOT EXISTS links(
            code     TEXT PRIMARY KEY,
            target_url   TEXT NOT NULL
            clicks   INTEGER NOT NULL DEAFULT 0 CHECK (cliks >= 0),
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
