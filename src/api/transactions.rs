//! Transaction repository — the only module that reads or writes rows.
//!
//! Every function takes an `access_token`. There is no anon-key read path by
//! design: with per-user RLS, an unauthenticated query returns an empty list,
//! which is a confusing failure. Requiring the token makes the dependency
//! explicit at the call site.

use reqwest::Method;

use super::client::{self, Auth, Config, TABLE};
use super::error::ApiError;
use crate::models::{NewTransaction, Transaction};

/// Upper bound on rows fetched in one request, so a long history cannot stall
/// the first paint. Raise it together with a real pagination story.
pub const FETCH_LIMIT: usize = 500;

/// Columns named explicitly rather than `select=*`.
///
/// This documents the contract with [`Transaction`] at the call site and keeps
/// payloads stable when the table gains columns.
const COLUMNS: &str = "id,occurred_at,kind,amount,category,note";

/// Fetch the signed-in user's transactions, newest first.
pub async fn list(access_token: &str) -> Result<Vec<Transaction>, ApiError> {
    let config = Config::from_env()?;

    let builder = client::request(
        Method::GET,
        config.rest(TABLE),
        &config,
        Auth::Bearer(access_token),
    )
    .query(&[
        ("select", COLUMNS),
        ("order", "occurred_at.desc"),
        ("limit", &FETCH_LIMIT.to_string()),
    ]);

    client::send_json(builder).await
}

/// Insert one transaction and return the persisted row.
///
/// `Prefer: return=representation` asks PostgREST to echo the inserted row, so
/// the UI can show the server's version — with its generated `id` and any
/// database-applied defaults — rather than optimistically re-rendering input.
pub async fn create(
    access_token: &str,
    transaction: &NewTransaction,
) -> Result<Transaction, ApiError> {
    let config = Config::from_env()?;

    let builder = client::request(
        Method::POST,
        config.rest(TABLE),
        &config,
        Auth::Bearer(access_token),
    )
    .query(&[("select", COLUMNS)])
    .header("Prefer", "return=representation")
    .header("Content-Type", "application/json")
    .json(transaction);

    // PostgREST returns an array even for a single-row insert.
    let mut rows: Vec<Transaction> = client::send_json(builder).await?;

    if rows.is_empty() {
        return Err(ApiError::Decode(
            "insert succeeded but returned no row".to_string(),
        ));
    }

    Ok(rows.remove(0))
}

/// Delete one transaction by id.
///
/// RLS scopes this to the owner: a request for someone else's id affects zero
/// rows rather than erroring, which is the intended behaviour.
pub async fn delete(access_token: &str, id: &str) -> Result<(), ApiError> {
    let config = Config::from_env()?;

    let builder = client::request(
        Method::DELETE,
        config.rest(TABLE),
        &config,
        Auth::Bearer(access_token),
    )
    .query(&[("id", format!("eq.{id}"))]);

    client::send_discard(builder).await
}

#[cfg(test)]
mod tests {
    use crate::models::{Transaction, TransactionKind};

    #[test]
    fn decodes_a_postgrest_payload() {
        let payload = r#"[
            {
                "id": "3f0c9a4e-9b23-4a1e-8c07-1b2d3e4f5a6b",
                "occurred_at": "2026-07-01T08:30:00+00:00",
                "kind": "expense",
                "amount": 249.75,
                "category": "Groceries",
                "note": "Weekly run"
            }
        ]"#;

        let rows: Vec<Transaction> = serde_json::from_str(payload).expect("payload decodes");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].kind, TransactionKind::Expense);
        assert_eq!(rows[0].amount, 249.75);
        assert_eq!(rows[0].category_or_default(), "Groceries");
    }

    #[test]
    fn nullable_columns_decode_to_none() {
        let payload = r#"[
            {
                "id": "1",
                "occurred_at": "2026-07-01T08:30:00Z",
                "kind": "income",
                "amount": 1000,
                "category": null,
                "note": null
            }
        ]"#;

        let rows: Vec<Transaction> = serde_json::from_str(payload).expect("payload decodes");
        assert_eq!(rows[0].category_or_default(), "Uncategorized");
        assert_eq!(rows[0].kind, TransactionKind::Income);
    }

    #[test]
    fn blank_category_falls_back_to_placeholder() {
        let payload = r#"[
            {
                "id": "1",
                "occurred_at": "2026-07-01T08:30:00Z",
                "kind": "expense",
                "amount": 10,
                "category": "   ",
                "note": null
            }
        ]"#;

        let rows: Vec<Transaction> = serde_json::from_str(payload).expect("payload decodes");
        assert_eq!(rows[0].category_or_default(), "Uncategorized");
    }
}
