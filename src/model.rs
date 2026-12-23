use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paste {
    pub content: String,
    pub expires: u64, // Unix timestamp
    pub remaining_reads: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePaste {
    pub content: String,
    pub expires_after: Option<u64>, // seconds, default: 1d, max: 7d
    pub max_reads: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePasteResponse {
    pub id: String,
    pub url_pretty: String,
    pub url_raw: String,
}
