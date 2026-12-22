use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateLink {
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct CreatedLink {
    pub code: String,
    pub short_url: String,
    pub target_url: String,
}

#[derive(Debug, Serialize)]
pub struct LinkDetails {
    pub code: String,
    pub short_url: String,
    pub target_url: String,
    pub clicks: i64,
    pub created_at: String,
}
