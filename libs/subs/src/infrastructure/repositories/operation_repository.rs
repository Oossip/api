use std::collections::HashMap;

use appcore::{common::AppResult, database::errors::DatabaseError};
use sqlx::{Pool, Postgres, Transaction};
use uuid::Uuid;

use crate::infrastructure::models::operation::{
    Operation, OperationTask, OperationTaskResult, OperationTaskRun, OperationTaskRunStatus,
    OperationTaskStatus,
};

pub struct OperationRepository {
    pool: Pool<Postgres>,
}

impl OperationRepository {
    pub fn new(pool: &Pool<Postgres>) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn create_operation(
        &self,
        name: String,
        description: String,
        lookup_key: String,
        cost: i32,
    ) -> AppResult<Operation> {
        let q = format!(include_str!("queries/operation_create.sql"));

        sqlx::query_as::<_, Operation>(&q)
            .bind(name)
            .bind(description)
            .bind(lookup_key)
            .bind(cost)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_operation(
        &self,
        id: Uuid,
        name: Option<String>,
        description: Option<String>,
        lookup_key: Option<String>,
        cost: Option<i32>,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<Operation>> {
        let q = format!(include_str!("queries/operation_update.sql"));

        let query = sqlx::query_as::<_, Operation>(&q)
            .bind(id)
            .bind(name)
            .bind(description)
            .bind(lookup_key)
            .bind(cost);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_operation_by_lookup_key(
        &self,
        lookup_key: &str,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<Operation>> {
        let q = format!(include_str!("queries/operation_find_by_lookup_key.sql"));

        let query = sqlx::query_as::<_, Operation>(&q).bind(lookup_key);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_operation_by_id(
        &self,
        id: &Uuid,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<Operation>> {
        let q = format!(include_str!("queries/operation_find_by_id.sql"));

        let query = sqlx::query_as::<_, Operation>(&q).bind(id);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_all_operation(
        &self,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Vec<Operation>> {
        let q = format!(include_str!("queries/operation_find_all.sql"));

        let query = sqlx::query_as::<_, Operation>(&q);

        let result = match trx {
            Some(tx) => query.fetch_all(&mut **tx).await,
            None => query.fetch_all(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    // Task
    pub async fn create_operation_task(
        &self,
        account_id: &Uuid,
        operation_id: &Uuid,
        cost: i32,
        payload: HashMap<String, serde_json::Value>,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<OperationTask> {
        let q = format!(include_str!("queries/operation_task_create.sql"));

        let query = sqlx::query_as::<_, OperationTask>(&q)
            .bind(account_id)
            .bind(operation_id)
            .bind(cost)
            .bind(serde_json::json!(payload));

        let result = match trx {
            Some(tx) => query.fetch_one(&mut **tx).await,
            None => query.fetch_one(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_operation_task(
        &self,
        id: Uuid,
        status: Option<OperationTaskStatus>,
        result_id: Option<&Uuid>,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<OperationTask>> {
        let q = format!(include_str!("queries/operation_task_update.sql"));

        let query = sqlx::query_as::<_, OperationTask>(&q)
            .bind(id)
            .bind(status)
            .bind(result_id);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    /// Not to be used
    /// @deprecated
    pub async fn worker_find_operation_task_by_operation_and_status(
        &self,
        operation_id: &Uuid,
        status: OperationTaskStatus,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Vec<OperationTask>> {
        let q = format!(include_str!(
            "queries/operation_task_find_by_status_and_operation_for_worker.sql"
        ));

        let query = sqlx::query_as::<_, OperationTask>(&q)
            .bind(operation_id)
            .bind(status);

        let result = match trx {
            Some(tx) => query.fetch_all(&mut **tx).await,
            None => query.fetch_all(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn worker_find_pending_operation_task_by_operation(
        &self,
        operation_id: &Uuid,
        limit: i32,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Vec<OperationTask>> {
        let q = format!(include_str!(
            "queries/operation_task_find_pending_by_operation_for_worker.sql"
        ));

        let query = sqlx::query_as::<_, OperationTask>(&q)
            .bind(limit)
            .bind(operation_id);

        let result = match trx {
            Some(tx) => query.fetch_all(&mut **tx).await,
            None => query.fetch_all(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    // Task Run
    pub async fn create_operation_task_run(
        &self,
        account_id: &Uuid,
        operation_id: &Uuid,
        task_id: &Uuid,
        payload: HashMap<String, serde_json::Value>,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<OperationTaskRun> {
        let q = format!(include_str!("queries/operation_task_run_create.sql"));

        let query = sqlx::query_as::<_, OperationTaskRun>(&q)
            .bind(account_id)
            .bind(operation_id)
            .bind(task_id)
            .bind(serde_json::json!(payload));

        let result = match trx {
            Some(tx) => query.fetch_one(&mut **tx).await,
            None => query.fetch_one(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_operation_task_run(
        &self,
        id: Uuid,
        status: Option<OperationTaskRunStatus>,
        message: Option<String>,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<OperationTaskRun>> {
        let q = format!(include_str!("queries/operation_task_run_update.sql"));

        let query = sqlx::query_as::<_, OperationTaskRun>(&q)
            .bind(id)
            .bind(status)
            .bind(message);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_operation_task_run_by_id(
        &self,
        id: Uuid,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<OperationTaskRun>> {
        let q = format!(include_str!("queries/operation_task_run_find_by_id.sql"));

        let query = sqlx::query_as::<_, OperationTaskRun>(&q)
            .bind(id);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    // Task Run Result
    pub async fn create_operation_task_result(
        &self,
        account_id: &Uuid,
        task_id: &Uuid,
        task_run_id: &Uuid,
        data: HashMap<String, serde_json::Value>,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<OperationTaskResult> {
        let q = format!(include_str!("queries/operation_task_result_create.sql"));

        let query = sqlx::query_as::<_, OperationTaskResult>(&q)
            .bind(account_id)
            .bind(task_id)
            .bind(task_run_id)
            .bind(serde_json::json!(data));

        let result = match trx {
            Some(tx) => query.fetch_one(&mut **tx).await,
            None => query.fetch_one(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn update_operation_task_result(
        &self,
        id: Uuid,
        data: HashMap<String, serde_json::Value>,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<OperationTaskResult>> {
        let q = format!(include_str!("queries/operation_task_result_update.sql"));

        let query = sqlx::query_as::<_, OperationTaskResult>(&q)
            .bind(id)
            .bind(serde_json::json!(data));

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_operation_task_result_by_operation_task_and_account(
        &self,
        operation_task_id: &Uuid,
        account_id: &Uuid,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<OperationTaskResult>> {
        let q = format!(include_str!(
            "queries/operation_task_result_find_by_operation_task_and_account.sql"
        ));
        let query = sqlx::query_as::<_, OperationTaskResult>(&q)
            .bind(operation_task_id)
            .bind(account_id);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }

    pub async fn find_operation_task_result_by_operation_task(
        &self,
        operation_task_id: &Uuid,
        trx: Option<&mut Transaction<'_, Postgres>>,
    ) -> AppResult<Option<OperationTaskResult>> {
        let q = format!(include_str!(
            "queries/operation_task_result_find_by_operation_task.sql"
        ));
        let query = sqlx::query_as::<_, OperationTaskResult>(&q).bind(operation_task_id);

        let result = match trx {
            Some(tx) => query.fetch_optional(&mut **tx).await,
            None => query.fetch_optional(&self.pool).await,
        };

        result.map_err(|e| DatabaseError::ReadError(e.to_string()).into())
    }
}
