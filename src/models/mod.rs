use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, Clone, FromRow)]
pub struct ShortLink {
    pub pk: String,
    pub url: String,
    pub add_time: String,
    pub add_user: String,
    pub title: String,
    pub flag: u8,
}

impl ShortLink {
    pub fn is_valid(&self) -> bool {
        self.flag == 1
    }
}