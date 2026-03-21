use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::NoContent;
use axum::routing::post;
use axum::{Json, Router};
use problemo::{Builder, Problem};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

enum Error<'a> {
    Transaction { account_id: Cow<'a, str>, transaction_id: Uuid, details: TransactionDetails },
}

impl From<Error<'_>> for Problem {
    fn from(error: Error<'_>) -> Self {
        match error {
            Error::Transaction { account_id, transaction_id, details } => Builder::new()
                .type_("http://localhost:3000/errors/transaction")
                .status(StatusCode::BAD_REQUEST)
                .title("Transaction Error")
                .detail(format!(
                    "Transaction failed with a delta of ${} on an account balance of ${}",
                    details.delta, details.account_balance
                ))
                .instance(format!(
                    "http://localhost:3000/accounts/{account_id}/transactions/{transaction_id}"
                ))
                .extensions(details)
                .build(),
        }
    }
}

#[derive(Serialize)]
struct TransactionDetails {
    account_balance: u32,
    delta: i32,
}

#[derive(Deserialize)]
struct Transaction {
    delta: i32,
}

#[derive(Clone, Default)]
struct AppState {
    account_balances: Arc<Mutex<HashMap<String, u32>>>,
}

async fn endpoint(
    State(state): State<AppState>,
    Path(account_id): Path<String>,
    Json(tx): Json<Transaction>,
) -> Result<NoContent, Problem> {
    let mut account_balances = state.account_balances.lock().unwrap();
    let mut balance = account_balances.entry(account_id.clone()).or_default();
    transaction(&mut balance, &account_id, tx)?;
    Ok(NoContent)
}

fn transaction<'a>(
    balance: &mut u32,
    account_id: &'a str,
    tx: Transaction,
) -> Result<(), Error<'a>> {
    let transaction_id = Uuid::new_v4();
    let new_balance = *balance as i32 + tx.delta;

    if new_balance < 0 {
        return Err(Error::Transaction {
            account_id: account_id.into(),
            transaction_id,
            details: TransactionDetails { account_balance: *balance, delta: tx.delta },
        });
    }

    *balance = new_balance as u32;
    Ok(())
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/accounts/{account_id}/transactions", post(endpoint))
        .with_state(AppState::default());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
