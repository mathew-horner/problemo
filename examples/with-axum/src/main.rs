//! Example of how to derive `Problem` in an Axum app.

#![expect(unused)]
use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, RwLock};

use axum::extract::{Path, State};
use axum::response::NoContent;
use axum::routing::{get, post};
use axum::{Json, Router};
use problemo::Problem;
use problemo_derive::Problem;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Problem)]
#[problem(default)]
enum Error<'a> {
    /// The requested account does not exist.
    #[problem(status = 404, title = "Account Not Found", detail = "account with id {0} not found")]
    NoAccount(Cow<'a, str>),

    /// The requested transaction does not exist.
    #[problem(
        status = 404,
        title = "Transaction Not Found",
        detail = "transaction with id {0} not found"
    )]
    NoTransaction(Uuid),

    /// The requested transaction failed.
    #[problem(
        title = "Transaction Failed",
        detail = "{detail}",
        instance = "{{BASE_URL}}/accounts/{account_id}/transactions/{transaction_id}",
        extensions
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

#[derive(Clone, Serialize)]
struct Transaction {
    /// Id of the transaction.
    id: Uuid,
    /// The amount of dollars withdrawn (negative `delta`) or deposited
    /// (positive `delta`).
    delta: i32,
    /// Account balance before the transaction.
    previous_balance: u32,
    /// Account balance after the transaction.
    balance: u32,
    /// Did the transaction succeed?
    success: bool,
}

struct Account {
    balance: u32,
    transactions: Vec<Transaction>,
}

#[derive(Clone, Default)]
struct AppState {
    /// Map of account ID -> account.
    accounts: Arc<RwLock<HashMap<String, Account>>>,
}

async fn post_transaction(
    State(state): State<AppState>,
    Path(account_id): Path<String>,
    Json(tx): Json<TransactionRequest>,
) -> Result<NoContent, Problem> {
    let mut accounts = state.accounts.write().unwrap();
    let mut account = accounts
        .get_mut(&account_id)
        .ok_or_else(|| Error::NoAccount(Cow::Borrowed(&account_id)))?;

    let transaction_id = Uuid::new_v4();
    let previous_balance = account.balance;
    let new_balance = account.balance as i32 + tx.delta;

    let result = if new_balance < 0 {
        Err(Error::Transaction {
            account_id: account_id.into(),
            transaction_id,
            detail: TransactionErrorDetails { account_balance: previous_balance, delta: tx.delta },
        })
    } else {
        account.balance = new_balance as u32;
        Ok(())
    };

    account.transactions.push(Transaction {
        id: transaction_id,
        delta: tx.delta,
        previous_balance,
        balance: account.balance,
        success: result.is_ok(),
    });

    result.map(|_| NoContent).map_err(Problem::from)
}

async fn get_transaction(
    State(state): State<AppState>,
    Path((account_id, transaction_id)): Path<(String, Uuid)>,
) -> Result<Json<Transaction>, Problem> {
    let accounts = state.accounts.read().unwrap();
    let account = accounts.get(&account_id).ok_or_else(|| Error::NoAccount(account_id.into()))?;

    let tx = account
        .transactions
        .iter()
        .find(|tx| tx.id == transaction_id)
        .cloned()
        .ok_or_else(|| Error::NoTransaction(transaction_id))?;

    Ok(Json(tx))
}

async fn list_transactions(
    State(state): State<AppState>,
    Path(account_id): Path<String>,
) -> Result<Json<Vec<Transaction>>, Problem> {
    let accounts = state.accounts.read().unwrap();
    let account = accounts.get(&account_id).ok_or_else(|| Error::NoAccount(account_id.into()))?;
    Ok(Json(account.transactions.clone()))
}

#[tokio::main]
async fn main() {
    problemo::register_global("BASE_URL", "http://localhost:3000");

    let mut state = AppState::default();
    state
        .accounts
        .write()
        .unwrap()
        .insert("abc".to_owned(), Account { balance: 10, transactions: Vec::new() });

    let app = Router::new()
        .route("/accounts/{account_id}/transactions", post(post_transaction))
        .route("/accounts/{account_id}/transactions/{transaction_id}", get(get_transaction))
        .route("/accounts/{account_id}/transactions", get(list_transactions))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("server listening at http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
