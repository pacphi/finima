//! Integration tests for finima-llm backends.
//!
//! These tests are ignored by default because they require a running Ollama
//! instance.
//!
//! Run locally:  make test-llm       (auto-starts Ollama, pulls model, runs tests)
//! Run manually: cargo test -p finima-llm --features ollama -- --ignored
//!
//! Environment variables:
//!   OLLAMA_URL         - Ollama endpoint (default: http://localhost:11434)
//!   OLLAMA_TEST_MODEL  - Model to use for tests (default: gemma4:e4b-it-q4_K_M)

use chrono::NaiveDate;
use finima_llm::{CategorizationBatch, LlmClient, TransactionInput};
use rust_decimal::Decimal;
use uuid::Uuid;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn make_test_batch(descriptions: Vec<&str>) -> CategorizationBatch {
    let transactions = descriptions
        .iter()
        .map(|desc| TransactionInput {
            id: Uuid::new_v4(),
            date: NaiveDate::from_ymd_opt(2026, 4, 11).unwrap(),
            amount: Decimal::new(-2500, 2), // -25.00
            description: desc.to_string(),
        })
        .collect();

    CategorizationBatch {
        transactions,
        user_overrides: vec![],
        category_hierarchy: vec![],
    }
}

fn make_recurring_group() -> finima_llm::RecurringGroupCandidate {
    use finima_llm::RecurringTransactionSummary;

    finima_llm::RecurringGroupCandidate {
        merchant_name: "Netflix".to_string(),
        transactions: vec![
            RecurringTransactionSummary {
                date: NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(),
                amount: Decimal::new(-1599, 2), // -15.99
                description: "NETFLIX.COM MONTHLY".to_string(),
            },
            RecurringTransactionSummary {
                date: NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(),
                amount: Decimal::new(-1599, 2),
                description: "NETFLIX.COM MONTHLY".to_string(),
            },
            RecurringTransactionSummary {
                date: NaiveDate::from_ymd_opt(2026, 3, 15).unwrap(),
                amount: Decimal::new(-1599, 2),
                description: "NETFLIX.COM MONTHLY".to_string(),
            },
        ],
        frequency_guess: "monthly".to_string(),
    }
}

// ===========================================================================
// Ollama Integration Tests (ignored, requires running Ollama)
// ===========================================================================

#[cfg(feature = "ollama")]
mod ollama_tests {
    use super::*;
    use finima_llm::OllamaClient;

    /// Ollama URL, overridable via `OLLAMA_URL` env var.
    fn ollama_url() -> String {
        std::env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434".to_string())
    }

    /// Test model, overridable via `OLLAMA_TEST_MODEL` env var.
    /// Must support tool calling — Gemma 4 is the minimum.
    fn ollama_model() -> String {
        std::env::var("OLLAMA_TEST_MODEL").unwrap_or_else(|_| "gemma4:e4b-it-q4_K_M".to_string())
    }

    /// Check if Ollama is reachable.
    async fn ollama_available() -> bool {
        reqwest::get(format!("{}/api/version", ollama_url()))
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }

    #[tokio::test]
    #[ignore = "requires running Ollama instance"]
    async fn ollama_categorize_single_transaction() {
        if !ollama_available().await {
            eprintln!("Skipping: Ollama not available at {}", ollama_url());
            return;
        }

        let client = OllamaClient::new(&ollama_url(), &ollama_model());
        let batch = make_test_batch(vec!["STARBUCKS STORE #1234"]);

        let results = client.categorize_batch(&batch).await;
        assert!(
            results.is_ok(),
            "Categorization failed: {:?}",
            results.err()
        );

        let results = results.unwrap();
        assert_eq!(results.len(), 1);
        assert!(!results[0].category.is_empty());
        assert!(results[0].confidence > 0.0);
    }

    #[tokio::test]
    #[ignore = "requires running Ollama instance"]
    async fn ollama_categorize_multiple_transactions() {
        if !ollama_available().await {
            eprintln!("Skipping: Ollama not available at {}", ollama_url());
            return;
        }

        let client = OllamaClient::new(&ollama_url(), &ollama_model());
        let batch = make_test_batch(vec![
            "STARBUCKS STORE #1234",
            "NETFLIX.COM MONTHLY",
            "SHELL OIL 57442",
        ]);

        let results = client.categorize_batch(&batch).await;
        assert!(
            results.is_ok(),
            "Categorization failed: {:?}",
            results.err()
        );

        let results = results.unwrap();
        assert_eq!(results.len(), 3);
        for result in &results {
            assert!(!result.category.is_empty());
            assert!(result.confidence > 0.0);
        }
    }

    #[tokio::test]
    #[ignore = "requires running Ollama instance"]
    async fn ollama_enrich_recurring() {
        if !ollama_available().await {
            eprintln!("Skipping: Ollama not available at {}", ollama_url());
            return;
        }

        let client = OllamaClient::new(&ollama_url(), &ollama_model());
        let group = make_recurring_group();

        let result = client.enrich_recurring(&group).await;
        assert!(result.is_ok(), "Enrichment failed: {:?}", result.err());

        let enrichment = result.unwrap();
        assert!(!enrichment.merchant_full_name.is_empty());
        assert!(!enrichment.category.is_empty());
        assert!(enrichment.confidence > 0.0);
    }

    #[tokio::test]
    #[ignore = "requires running Ollama instance"]
    async fn ollama_generate_insight() {
        if !ollama_available().await {
            eprintln!("Skipping: Ollama not available at {}", ollama_url());
            return;
        }

        let client = OllamaClient::new(&ollama_url(), &ollama_model());
        let result = client
            .generate_insight("Monthly spending: $3000 on housing, $500 on food")
            .await;

        assert!(
            result.is_ok(),
            "Insight generation failed: {:?}",
            result.err()
        );
        assert!(!result.unwrap().is_empty());
    }
}
