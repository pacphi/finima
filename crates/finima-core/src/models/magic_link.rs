use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct MagicLink {
    pub id: Uuid,
    pub email: String,
    pub token_hash: String,
    #[sqlx(try_from = "jiff_sqlx::Timestamp")]
    pub expires_at: Timestamp,
    #[sqlx(try_from = "crate::db_time::NullableTimestamp")]
    pub used_at: Option<Timestamp>,
}
