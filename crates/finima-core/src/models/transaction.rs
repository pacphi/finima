use jiff::civil::Date;
use jiff::Timestamp;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::TransactionDirection;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Transaction {
    pub id: Uuid,
    pub account_id: Uuid,
    #[sqlx(try_from = "jiff_sqlx::Date")]
    pub date: Date,
    pub amount: Decimal,
    pub description: String,
    pub original_description: String,
    pub category: Option<String>,
    pub subcategory: Option<String>,
    pub merchant_name: Option<String>,
    pub tags: Vec<String>,
    pub notes: Option<String>,
    pub is_recurring: bool,
    pub recurring_group_id: Option<Uuid>,
    pub llm_confidence: Option<f64>,
    pub user_overridden: bool,
    pub dedup_hash: String,
    #[sqlx(try_from = "jiff_sqlx::Timestamp")]
    pub created_at: Timestamp,
    /// Canonical direction relative to the account (set by SignNormalizer at import time).
    /// `None` means a legacy row that has not yet been normalized; downstream queries
    /// (Sankey, reports) should treat NULL as "unknown — exclude" until backfilled.
    /// See ADR-018.
    pub direction: Option<TransactionDirection>,
}
