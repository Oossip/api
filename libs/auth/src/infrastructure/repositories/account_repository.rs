use appcore::{common::AppResult, database::errors::DatabaseError};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::infrastructure::models::Account;

pub struct AccountRepository {
    pool: Pool<Postgres>,
}

impl AccountRepository {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl AccountRepository {
    pub async fn create_account(&self, user_id: &Uuid) -> AppResult<Account> {
        let q = format!(include_str!("queries/account_create.sql"));

        sqlx::query_as::<_, Account>(&q)
            .bind(user_id)
            .bind("".to_string())
            .bind("".to_string())
            .bind("".to_string())
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_account(
        &self,
        user_id: Uuid,
        firstname: Option<String>,
        lastname: Option<String>,
        avatar_url: Option<String>,
    ) -> AppResult<Option<Account>> {
        let q = format!(include_str!("queries/account_update.sql"));

        sqlx::query_as::<_, Account>(&q)
            .bind(user_id)
            .bind(firstname)
            .bind(lastname)
            .bind(avatar_url)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_account_by_id(&self, id: &Uuid) -> AppResult<Option<Account>> {
        let q = format!(include_str!("queries/account_find_by_id.sql"));

        sqlx::query_as::<_, Account>(&q)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_accounts_by_user(&self, user_id: &Uuid) -> AppResult<Vec<Account>> {
        let q = format!(include_str!("queries/account_find_by_user_id.sql"));

        sqlx::query_as::<_, Account>(&q)
            .bind(user_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
}
