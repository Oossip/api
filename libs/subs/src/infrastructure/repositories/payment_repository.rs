use appcore::{common::AppResult, database::errors::DatabaseError};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::infrastructure::models::payment::{Payment, PaymentStatus};

pub struct PaymentRepository {
    pool: Pool<Postgres>,
}

impl PaymentRepository {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl PaymentRepository {
    pub async fn create_payment(
        &self,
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
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_payment(
        &self,
        payment_id: Uuid,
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
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_payment_by_id(&self, id: Uuid) -> AppResult<Option<Payment>> {
        let q = format!(include_str!("queries/payment_find_by_id.sql"));

        sqlx::query_as::<_, Payment>(&q)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_payments_account_id_and_by_status(
        &self,
        account_id: &Uuid,
        payment_status: PaymentStatus,
    ) -> AppResult<Vec<Payment>> {
        let q = format!(include_str!(
            "queries/payment_find_by_account_and_status.sql"
        ));

        sqlx::query_as::<_, Payment>(&q)
            .bind(account_id)
            .bind(payment_status)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_payment_by_subscription_and_status(
        &self,
        subscription_id: &Uuid,
        payment_status: PaymentStatus,
    ) -> AppResult<Vec<Payment>> {
        let q = format!(include_str!(
            "queries/payment_find_by_subscription_and_status.sql"
        ));

        sqlx::query_as::<_, Payment>(&q)
            .bind(subscription_id)
            .bind(payment_status)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_payment_last_by_subscription_and_status(
        &self,
        subscription_id: &Uuid,
        payment_status: PaymentStatus,
    ) -> AppResult<Option<Payment>> {
        let q = format!(include_str!(
            "queries/payment_find_last_by_subscription_and_status.sql"
        ));

        sqlx::query_as::<_, Payment>(&q)
            .bind(subscription_id)
            .bind(payment_status)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_payment_last_by_subscription(
        &self,
        subscription_id: &Uuid,
    ) -> AppResult<Option<Payment>> {
        let q = format!(include_str!(
            "queries/payment_find_last_by_subscription.sql"
        ));

        sqlx::query_as::<_, Payment>(&q)
            .bind(subscription_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
}
