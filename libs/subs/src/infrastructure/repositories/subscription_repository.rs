use appcore::{common::AppResult, database::errors::DatabaseError};
use chrono::{DateTime, Utc};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::infrastructure::models::subsctiption::{Plan, Subscription, SubscriptionStatus};

pub struct SubscriptionRepository {
    pool: Pool<Postgres>,
}

impl SubscriptionRepository {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn create_plan(
        &self,
        name: String,
        monthly_price_cents: i32,
        monthly_credits: i32,
    ) -> AppResult<Plan> {
        let q = format!(include_str!("queries/plan_create.sql"));

        sqlx::query_as::<_, Plan>(&q)
            .bind(name)
            .bind(monthly_price_cents)
            .bind(monthly_credits)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
    pub async fn update_plan(
        &self,
        id: Uuid,
        name: Option<String>,
        monthly_price_cents: Option<i32>,
        monthly_credits: Option<i32>,
        is_active: Option<bool>,
    ) -> AppResult<Option<Plan>> {
        let q = format!(include_str!("queries/plan_update.sql"));

        sqlx::query_as::<_, Plan>(&q)
            .bind(id)
            .bind(name)
            .bind(monthly_price_cents)
            .bind(monthly_credits)
            .bind(is_active)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_plan_by_id(&self, id: &Uuid) -> AppResult<Option<Plan>> {
        let q = format!(include_str!("queries/plan_find_by_id.sql"));

        sqlx::query_as::<_, Plan>(&q)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_plan_by_name(&self, name: String) -> AppResult<Option<Plan>> {
        let q = format!(include_str!("queries/plan_find_by_name.sql"));

        sqlx::query_as::<_, Plan>(&q)
            .bind(name)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_all_plans(&self) -> AppResult<Vec<Plan>> {
        let q = format!(include_str!("queries/plan_find_all.sql"));

        sqlx::query_as::<_, Plan>(&q)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_all_active_plans(&self) -> AppResult<Vec<Plan>> {
        let q = format!(include_str!("queries/plan_find_all_active.sql"));

        sqlx::query_as::<_, Plan>(&q)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn create_subscription(
        &self,
        account_id: &Uuid,
        plan_id: &Uuid,
        current_period_start: &DateTime<Utc>,
        current_period_end: &DateTime<Utc>,
    ) -> AppResult<Subscription> {
        let q = format!(include_str!("queries/subscription_create.sql"));

        sqlx::query_as::<_, Subscription>(&q)
            .bind(account_id)
            .bind(plan_id)
            .bind(current_period_start)
            .bind(current_period_end)
            .bind(SubscriptionStatus::PendingPayment)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }


    pub async fn update_subscription(
        &self,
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
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_subscriptions_by_account(
        &self,
        account_id: &Uuid,
    ) -> AppResult<Vec<Subscription>> {
        let q = format!(include_str!("queries/subscription_find_by_account.sql"));

        sqlx::query_as::<_, Subscription>(&q)
            .bind(account_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_subscription_by_id_and_account(
        &self,
        subscription_id: &Uuid,
        account_id: &Uuid,
    ) -> AppResult<Option<Subscription>> {
        let q = format!(include_str!("queries/subscription_find_by_id_account.sql"));

        sqlx::query_as::<_, Subscription>(&q)
            .bind(subscription_id)
            .bind(account_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_active_subscription_by_account(
        &self,
        account_id: &Uuid,
    ) -> AppResult<Option<Subscription>> {
        let q = format!(include_str!("queries/subscription_find_one_active_by_account.sql"));

        sqlx::query_as::<_, Subscription>(&q)
            .bind(account_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_subscription_by_id(&self, id: &Uuid) -> AppResult<Option<Subscription>> {
        let q = format!(include_str!("queries/subscription_find_by_id.sql"));

        sqlx::query_as::<_, Subscription>(&q)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
}
