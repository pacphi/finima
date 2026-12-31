use jiff::civil::Date;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Budget {
    pub id: Uuid,
    pub portfolio_id: Uuid,
    pub category: String,
    pub monthly_limit: Decimal,
    pub rollover: bool,
    #[sqlx(try_from = "jiff_sqlx::Date")]
    pub month: Date,
}
