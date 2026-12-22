use std::{env, net::SocketAddr};

pub struct Config {
    pub database_url: String,
    pub base_url: String,
    pub bind_addr: SocketAddr,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://rustrl.db".into());
        let base_url = env::var("BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3000".into())
            .trim_end_matches('/')
            .to_owned();

        let bind_addr = env::var("BIND_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:3000".into())
            .parse()?;

        Ok(Self {
            database_url,
            base_url,
            bind_addr,
        })
    }
}
