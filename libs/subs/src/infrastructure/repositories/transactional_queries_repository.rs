use appcore::{
    common::AppResult,
    database::errors::DatabaseError,
};
use chrono::{DateTime, Utc};
use sqlx::{Pool, Postgres, Transaction};
use uuid::Uuid;

use crate::infrastructure::models::{
    payment::{Payment, PaymentStatus},
    subsctiption::{Subscription, SubscriptionStatus},
    wallet::{CreditTransactionType, CreditWallet, CreditWalletTransaction},
};

pub struct TransactionQueriesRepository {
    pool: Pool<Postgres>,
}

impl TransactionQueriesRepository {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl TransactionQueriesRepository {
    pub async fn start_transaction(&self) -> AppResult<Transaction<'_, Postgres>> {
        self.pool
            .begin()
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn commit_transaction(trx: Transaction<'_, Postgres>) -> AppResult<()> {
        trx.commit()
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn rollback_transaction(trx: Transaction<'_, Postgres>) -> AppResult<()> {
        trx.rollback()
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn create_payment(
        trx: &mut Transaction<'_, Postgres>,
        account_id: &Uuid,
        subscription_id: Option<&Uuid>,
        amount_cents: i32,
        currency: String,
        credits_granted: i32,
        provider: String,
        provider_payment_id: String,
        status: PaymentStatus,
    ) -> AppResult<Payment> {
        let q = format!(include_str!("queries/payment_create.sql"));

        sqlx::query_as::<_, Payment>(&q)
            .bind(account_id)
            .bind(subscription_id)
            .bind(amount_cents)
            .bind(currency)
            .bind(credits_granted)
            .bind(provider)
            .bind(provider_payment_id)
            .bind(status)
            .fetch_one(&mut **trx)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_payment(
        trx: &mut Transaction<'_, Postgres>,
        payment_id: &Uuid,
        amount_cents: Option<i32>,
        currency: Option<String>,
        credits_granted: Option<i32>,
        provider: Option<String>,
        provider_payment_id: Option<String>,
        status: Option<PaymentStatus>,
    ) -> AppResult<Option<Payment>> {
        let q = format!(include_str!("queries/payment_update.sql"));

        sqlx::query_as::<_, Payment>(&q)
            .bind(payment_id)
            .bind(amount_cents)
            .bind(currency)
            .bind(credits_granted)
            .bind(provider)
            .bind(provider_payment_id)
            .bind(status)
            .fetch_optional(&mut **trx)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_subscription(
        trx: &mut Transaction<'_, Postgres>,
        id: &Uuid,
        status: Option<SubscriptionStatus>,
        current_period_start: Option<DateTime<Utc>>,
        current_period_end: Option<DateTime<Utc>>,
        cancel_at_period_end: Option<bool>,
    ) -> AppResult<Option<Subscription>> {
        let q = format!(include_str!("queries/subscription_update.sql"));

        sqlx::query_as::<_, Subscription>(&q)
            .bind(id)
            .bind(status)
            .bind(current_period_start)
            .bind(current_period_end)
            .bind(cancel_at_period_end)
            .fetch_optional(&mut **trx)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn create_credit_wallet(
        trx: &mut Transaction<'_, Postgres>,
        account_id: &Uuid,
    ) -> AppResult<CreditWallet> {
        let q = format!(include_str!("queries/credit_wallet_create.sql"));

        sqlx::query_as::<_, CreditWallet>(&q)
            .bind(account_id)
            .fetch_one(&mut **trx)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_credit_wallet(
        trx: &mut Transaction<'_, Postgres>,
        id: &Uuid,
        balance: Option<i32>,
    ) -> AppResult<Option<CreditWallet>> {
        let q = format!(include_str!("queries/credit_wallet_update.sql"));

        sqlx::query_as::<_, CreditWallet>(&q)
            .bind(id)
            .bind(balance)
            .fetch_optional(&mut **trx)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn create_wallet_transaction(
        trx: &mut Transaction<'_, Postgres>,
        wallet_id: &Uuid,
        amount: i32,
        tx_type: CreditTransactionType,
        reference_id: Option<Uuid>,
        reference_notes: String,
    ) -> AppResult<CreditWalletTransaction> {
        let q = format!(include_str!("queries/credit_transaction_create.sql"));

        sqlx::query_as::<_, CreditWalletTransaction>(&q)
            .bind(wallet_id)
            .bind(amount)
            .bind(tx_type)
            .bind(reference_id)
            .bind(reference_notes)
            .fetch_one(&mut **trx)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
}
