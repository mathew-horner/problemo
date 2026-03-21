//! Example of how to derive `Problem` in an Axum app.

#![expect(unused)]
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::response::NoContent;
use axum::routing::post;
use axum::{Json, Router};
use problemo::Problem;
use problemo_derive::Problem;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Problem)]
enum Error<'a> {
    /// The requested transaction failed.
    #[problem(
        type_ = "TRANSACTION",
        status = 400,
        title = "Transaction Failed",
        detail = "{detail}",
        instance = "{{BASE_URL}}/accounts/{account_id}/transactions/{transaction_id}"
    )]
    Transaction { account_id: Cow<'a, str>, transaction_id: Uuid, detail: TransactionErrorDetails },
}

#[derive(Serialize)]
struct TransactionErrorDetails {
    /// The account balance at the time of the transaction.
    account_balance: u32,
    /// The requested transaction delta.
    delta: i32,
}

impl fmt::Display for TransactionErrorDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "could not apply transaction with delta of ${} to account with a balance of ${}",
            self.delta, self.account_balance
        )
    }
}

#[derive(Deserialize)]
struct TransactionRequest {
    /// The amount of dollars to withdraw (negative `delta`) or deposit
    /// (positive `delta`).
    delta: i32,
}

#[derive(Clone, Default)]
struct AppState {
    /// Map of account ID -> current balance.
    account_balances: Arc<Mutex<HashMap<String, u32>>>,
}

async fn endpoint(
    State(state): State<AppState>,
    Path(account_id): Path<String>,
    Json(tx): Json<TransactionRequest>,
) -> Result<NoContent, Problem> {
    let mut account_balances = state.account_balances.lock().unwrap();

    // For the purposes of this example, initialize new accounts with a balance of 0
    // on the first request.
    let mut balance = account_balances.entry(account_id.clone()).or_default();

    transact(&mut balance, &account_id, tx)?;
    Ok(NoContent)
}

/// Helper function that returns our custom `Error` type. The endpoint body
/// converts that to `Problem` and returns it instead since it is the type that
/// implements Axum's `IntoResponse` trait.
fn transact<'a>(
    balance: &mut u32,
    account_id: &'a str,
    tx: TransactionRequest,
) -> Result<(), Error<'a>> {
    let transaction_id = Uuid::new_v4();
    let new_balance = *balance as i32 + tx.delta;

    if new_balance < 0 {
        return Err(Error::Transaction {
            account_id: account_id.into(),
            transaction_id,
            detail: TransactionErrorDetails { account_balance: *balance, delta: tx.delta },
        });
    }

    *balance = new_balance as u32;
    Ok(())
}

#[tokio::main]
async fn main() {
    problemo::register_global("BASE_URL", "http://localhost:3000");

    let app = Router::new()
        .route("/accounts/{account_id}/transactions", post(endpoint))
        .with_state(AppState::default());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
