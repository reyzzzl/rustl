use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateLink {
    pub url: String,
    pub code: Option<String>,
    pub expires_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreatedLink {
    pub code: String,
    pub short_url: String,
    pub target_url: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LinkDetails {
    pub code: String,
    pub short_url: String,
    pub target_url: String,
    pub clicks: i64,
    pub expires_at: Option<String>,
    pub created_at: String,
}
