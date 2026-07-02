use appcore::{common::AppResult, database::errors::DatabaseError};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::infrastructure::models::{Account, User};

#[derive(sqlx::FromRow)]
struct RolesRow {
    roles: Vec<String>,
}

pub struct UserRepository {
    pool: Pool<Postgres>,
}

impl UserRepository {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }
}

impl UserRepository {
    pub async fn find_user_by_email(&self, email: &str) -> AppResult<Option<User>> {
        let q = format!(include_str!("queries/user_find_by_email.sql"));

        sqlx::query_as::<_, User>(&q)
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_user_by_email_active(&self, email: &str) -> AppResult<Option<User>> {
        let q = format!(include_str!("queries/user_find_by_email_and_active.sql"));

        sqlx::query_as::<_, User>(&q)
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_user_by_id(&self, id: Uuid) -> AppResult<Option<User>> {
        let q = format!(include_str!("queries/user_find_by_id.sql"));

        sqlx::query_as::<_, User>(&q)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn user_exists(&self, email: &str) -> AppResult<bool> {
        Ok(self
            .find_user_by_email_active(email)
            .await
            .unwrap()
            .is_some())
    }

    pub async fn create_user(&self, email: &str, password_hash: &str) -> AppResult<User> {
        let q = format!(include_str!("queries/user_create.sql"));

        sqlx::query_as::<_, User>(&q)
            .bind(email)
            .bind(password_hash)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_user(
        &self,
        user_id: Uuid,
        email: Option<String>,
        is_active: Option<bool>,
    ) -> AppResult<Option<User>> {
        let q = format!(include_str!("queries/user_update.sql"));

        sqlx::query_as::<_, User>(&q)
            .bind(user_id)
            .bind(email)
            .bind(is_active)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_user_password(
        &self,
        user_id: &Uuid,
        password_hash: &str,
    ) -> AppResult<Option<User>> {
        let q = format!(include_str!("queries/user_update_password.sql"));

        sqlx::query_as::<_, User>(&q)
            .bind(user_id)
            .bind(password_hash)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_user_roles(&self, user_id: &Uuid) -> AppResult<Vec<String>> {
        let q = include_str!("queries/user_get_roles.sql");

        let row = sqlx::query_as::<_, RolesRow>(q)
            .bind(user_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()))?;

        Ok(row.roles)
    }

    pub async fn find_account_by_email(&self, email: &str) -> AppResult<Option<Account>> {
        let q = format!(include_str!("queries/user_find_by_email.sql"));

        sqlx::query_as::<_, Account>(&q)
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
}
