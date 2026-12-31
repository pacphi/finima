//! Decoding for nullable date and time columns.
//!
//! `jiff_sqlx` supplies the wrapper types that read `date` and `timestamptz`
//! columns. `#[sqlx(try_from = "...")]` can't turn an `Option` of a wrapper
//! into an `Option` of the Jiff type, so these two bridge the gap.

/// A nullable `date` column.
#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct NullableDate(Option<jiff_sqlx::Date>);

impl From<NullableDate> for Option<jiff::civil::Date> {
    fn from(value: NullableDate) -> Self {
        value.0.map(|d| d.to_jiff())
    }
}

/// A nullable `timestamptz` column.
#[derive(sqlx::Type)]
#[sqlx(transparent)]
pub struct NullableTimestamp(Option<jiff_sqlx::Timestamp>);

impl From<NullableTimestamp> for Option<jiff::Timestamp> {
    fn from(value: NullableTimestamp) -> Self {
        value.0.map(|t| t.to_jiff())
    }
}
