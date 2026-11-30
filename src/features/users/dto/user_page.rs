use chrono::{DateTime, Utc};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserPage {
    pub id: i64,
    pub username: String,
    pub disabled: bool,
    pub age: u8,
    pub created_at: DateTime<Utc>,
    pub creator_id: i64,
    pub email: String,
    pub name: String,
    pub website: String,
}
