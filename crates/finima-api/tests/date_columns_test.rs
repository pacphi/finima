//! Date and time values must reach PostgreSQL, and come back, unchanged.
//!
//! Each check compares what the repository returns with the text PostgreSQL
//! prints for the stored value, so a shifted day can't cancel itself out.

mod common;

use common::{seed_test_db, setup_test_db, TestAppState};
use finima_core::TransactionDirection;
use finima_db::repos::transaction_repo::{NewTransaction, Pagination, Sort, TransactionFilters};
use jiff::civil::{date, Date};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

/// Before and after PostgreSQL's 2000-01-01 epoch, plus a leap day.
fn sample_dates() -> [Date; 4] {
    [
        date(1969, 12, 31),
        date(2000, 1, 1),
        date(2024, 2, 29),
        date(2026, 12, 31),
    ]
}

async fn any_account(pool: &PgPool) -> (Uuid, Uuid) {
    sqlx::query_as("SELECT id, portfolio_id FROM accounts ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .expect("seeded account")
}

#[tokio::test]
async fn required_and_nullable_date_columns() {
    let pool = setup_test_db().await;
    seed_test_db(&pool).await;
    let state = TestAppState::new(pool.clone());
    let (_, portfolio_id) = any_account(&pool).await;

    for expected in sample_dates().map(Some).into_iter().chain([None]) {
        let goal = state
            .savings_goal_repo()
            .create(portfolio_id, "Goal", Decimal::ONE, expected, None)
            .await
            .expect("create goal");
        assert_eq!(goal.target_date, expected);

        let stored: Option<String> =
            sqlx::query_scalar("SELECT target_date::text FROM savings_goals WHERE id = $1")
                .bind(goal.id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(stored, expected.map(|d| d.to_string()));
    }
}

#[tokio::test]
async fn bulk_insert_and_date_filters() {
    let pool = setup_test_db().await;
    seed_test_db(&pool).await;
    let state = TestAppState::new(pool.clone());
    let (account_id, _) = any_account(&pool).await;

    let marker = format!("DATE-TEST-{}", Uuid::new_v4());
    let rows = sample_dates().map(|date| NewTransaction {
        account_id,
        date,
        amount: Decimal::ONE,
        description: marker.clone(),
        original_description: marker.clone(),
        category: None,
        subcategory: None,
        merchant_name: None,
        memo: None,
        dedup_hash: format!("{marker}-{date}"),
        direction: TransactionDirection::Inflow,
    });
    let inserted = state
        .transaction_repo()
        .bulk_insert(account_id, &rows)
        .await
        .expect("bulk insert");
    assert_eq!(inserted, rows.len());

    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT date::text FROM transactions WHERE description = $1 ORDER BY date",
    )
    .bind(&marker)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(stored, sample_dates().map(|d| d.to_string()));

    // Both ends of the filter are inclusive.
    let filters = TransactionFilters {
        date_from: Some(date(2000, 1, 1)),
        date_to: Some(date(2024, 2, 29)),
        search_text: Some(marker),
        ..Default::default()
    };
    let sort = Sort {
        direction: "asc".to_string(),
        ..Default::default()
    };
    let (found, total) = state
        .transaction_repo()
        .list(&filters, &Pagination::default(), &sort)
        .await
        .expect("list");
    assert_eq!(total, 2);
    let found: Vec<Date> = found.iter().map(|t| t.date).collect();
    assert_eq!(found, [date(2000, 1, 1), date(2024, 2, 29)]);
}

#[tokio::test]
async fn nullable_timestamp_column() {
    let pool = setup_test_db().await;
    let state = TestAppState::new(pool.clone());
    let hash = Uuid::new_v4().to_string();
    let expires_at: jiff::Timestamp = "2026-12-31T23:59:59.123456Z".parse().unwrap();

    let link = state
        .magic_link_repo()
        .create_magic_link("dates@finima.local", &hash, expires_at)
        .await
        .expect("create link");
    assert_eq!(link.expires_at, expires_at);
    assert_eq!(link.used_at, None);

    let stored: String = sqlx::query_scalar(
        "SELECT to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS.US') \
         FROM magic_links WHERE id = $1",
    )
    .bind(link.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(stored, "2026-12-31 23:59:59.123456");

    state.magic_link_repo().mark_used(link.id).await.unwrap();
    let used = state
        .magic_link_repo()
        .find_by_token_hash(&hash)
        .await
        .unwrap()
        .expect("link exists");
    let age = jiff::Timestamp::now().duration_since(used.used_at.expect("used_at is set"));
    assert!(
        age.as_secs().abs() < 300,
        "used_at should be about now: {age:?}"
    );
}
