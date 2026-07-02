use appcore::{common::AppResult, database::errors::DatabaseError};
use sqlx::{Pool, Postgres, Transaction};
use uuid::Uuid;

use crate::infrastructure::models::wallet::{
    CreditTransactionType, CreditWallet, CreditWalletTransaction,
};

pub struct CreditWalletRepostory {
    pool: Pool<Postgres>,
}

impl CreditWalletRepostory {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl CreditWalletRepostory {
    pub async fn create_credit_wallet(&self, account_id: &Uuid) -> AppResult<CreditWallet> {
        let q = format!(include_str!("queries/credit_wallet_create.sql"));

        sqlx::query_as::<_, CreditWallet>(&q)
            .bind(account_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_credit_wallet(
        &self,
        id: &Uuid,
        balance: Option<i32>,
    ) -> AppResult<Option<CreditWallet>> {
        let q = format!(include_str!("queries/credit_wallet_update.sql"));

        sqlx::query_as::<_, CreditWallet>(&q)
            .bind(id)
            .bind(balance)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_credit_wallet_locked(
        &self,
        id: &Uuid,
        balance: Option<i32>,
        trx: &mut Transaction<'_, Postgres>,
    ) -> AppResult<Option<CreditWallet>> {
        let q = format!(include_str!("queries/credit_wallet_update_locked.sql"));

        let query = sqlx::query_as::<_, CreditWallet>(&q).bind(id).bind(balance);

        query
            .fetch_optional(&mut **trx)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_credit_wallet_by_account(
        &self,
        account_id: &Uuid,
    ) -> AppResult<Option<CreditWallet>> {
        let q = format!(include_str!("queries/credit_wallet_find_by_account.sql"));

        sqlx::query_as::<_, CreditWallet>(&q)
            .bind(account_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn create_wallet_transaction(
        &self,
        wallet_id: Uuid,
        amount: i32,
        tx_type: CreditTransactionType,
        reference_id: Uuid,
        reference_notes: String,
    ) -> AppResult<CreditWalletTransaction> {
        let q = format!(include_str!("queries/credit_transaction_create.sql"));

        sqlx::query_as::<_, CreditWalletTransaction>(&q)
            .bind(wallet_id)
            .bind(amount)
            .bind(tx_type)
            .bind(reference_id)
            .bind(reference_notes)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_credit_transaction(
        &self,
        amount: Option<i32>,
        tx_type: Option<CreditTransactionType>,
        reference_id: Option<Uuid>,
        reference_notes: Option<String>,
        reference_json: Option<String>,
    ) -> AppResult<Option<CreditWalletTransaction>> {
        let q = format!(include_str!("queries/credit_transaction_update.sql"));

        sqlx::query_as::<_, CreditWalletTransaction>(&q)
            .bind(amount)
            .bind(tx_type)
            .bind(reference_id)
            .bind(reference_notes)
            .bind(reference_json)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_credits_transaction_by_wallet(
        &self,
        wallet_id: Uuid,
    ) -> AppResult<Vec<CreditWalletTransaction>> {
        let q = format!(include_str!(
            "queries/credit_transaction_find_by_wallet.sql"
        ));

        sqlx::query_as::<_, CreditWalletTransaction>(&q)
            .bind(wallet_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
}
