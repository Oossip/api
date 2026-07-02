use std::collections::HashMap;

use appcore::{
    common::{AppResult, error::app::AppError},
    state::AppState,
};
use serde_json::Value;
use uuid::Uuid;

use crate::infrastructure::{
    models::{
        operation::{
            OperationTask, OperationTaskResult, OperationTaskRun, OperationTaskRunStatus,
            OperationTaskStatus,
        },
        wallet::CreditTransactionType,
    },
    repositories::{
        credit_wallet_repository::CreditWalletRepostory, operation_repository::OperationRepository,
        transactional_queries_repository::TransactionQueriesRepository,
    },
};

pub struct OperationService {
    app_state: AppState,
}

impl OperationService {
    pub fn new(app_state: &AppState) -> Self {
        Self {
            // TODO: review this and use arc + clone to increase only the counter ref
            app_state: app_state.clone(),
        }
    }
}

impl OperationService {
    /// Create a new task on an operation
    /// The account id needs to be check as owner by the authenticated user
    /// before calling this function
    #[tracing::instrument(skip(self, payload))]
    pub async fn create_operation_task(
        &self,
        account_id: &Uuid,
        operation_lookup_key: &str,
        payload: HashMap<String, Value>,
    ) -> AppResult<OperationTask> {
        let di_container = self.app_state.clone().di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();
        let credit_wallet_repository = di_container.resolve::<CreditWalletRepostory>().unwrap();
        let transaction_queries_repository = di_container
            .resolve::<TransactionQueriesRepository>()
            .unwrap();

        // TODO: cache this constant operation calls
        let db_operation = operation_repository
            .find_operation_by_lookup_key(operation_lookup_key, None)
            .await?
            .ok_or_else(|| AppError::Validation(String::from("Operation does not exists")))?;

        // TODO: validate the operation body based on the operation
        // type
        // [CRITICAL] Since we will start with youtube(link or image the video title/channel and date of publication)

        // [TODO] For future usage
        // TODO: Create operation for the user
        // TODO: wrap in a rate limiter using cached counter + sleep (use appcore cache module)
        // If not maximum create the operation, else return a rate limiter response

        // Validate that the account has the suffcient balance for the operation
        let db_credit_wallet = credit_wallet_repository
            .find_credit_wallet_by_account(account_id)
            .await?
            .ok_or_else(|| AppError::Validation(String::from("Account does not exist")))?;

        if db_credit_wallet.balance - db_operation.cost < 0 {
            tracing::warn!(
                "Account {} with zero credit trying to execute an operation",
                account_id
            );
            // todo: use another error here
            return Err(AppError::Unauthorized);
        }

        // Now we can create the operation and update the credit wallet balance within a transaction
        // Needs to lock the wallet row
        // [START]
        let mut trx = transaction_queries_repository.start_transaction().await?;

        credit_wallet_repository
            .update_credit_wallet_locked(
                &db_credit_wallet.id,
                Some(db_credit_wallet.balance - db_operation.cost),
                &mut trx,
            )
            .await?;

        TransactionQueriesRepository::create_wallet_transaction(
            &mut trx,
            &db_credit_wallet.id,
            // [NOTE] Pay attention to the -1. It's because we are consuming credit
            db_operation.cost * (-1),
            CreditTransactionType::Consume,
            None,
            String::from("Trial Set"),
        )
        .await?;

        let task = operation_repository
            .create_operation_task(
                account_id,
                &db_operation.id,
                db_operation.cost,
                payload,
                Some(&mut trx),
            )
            .await?;

        TransactionQueriesRepository::commit_transaction(trx).await?;
        // [END]

        tracing::info!("Operation {} task created", db_operation.name);

        Ok(task)
    }

    pub async fn get_result_for_task(
        &self,
        account_id: &Uuid,
        operation_task_id: &Uuid,
    ) -> AppResult<Option<OperationTaskResult>> {
        let di_container = self.app_state.clone().di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();

        operation_repository
            .find_operation_task_result_by_operation_task_and_account(
                operation_task_id,
                account_id,
                None,
            )
            .await
    }

    //-- [START] Worker
    /// List tasks that will be handled by workers
    /// Here worker needs to provide their consistent hashing id or range
    /// In order to select only tasks that are dedicated to it
    pub async fn worker_list_operation_tasks(
        &self,
        operation_id: &Uuid,
    ) -> AppResult<Vec<OperationTask>> {
        let di_container = self.app_state.clone().di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();

        let tasks = operation_repository
            .worker_find_operation_task_by_operation_and_status(
                operation_id,
                OperationTaskStatus::Pending,
                None,
            )
            .await?;

        Ok(tasks)
    }

    /// Start processing an operation task. It creates a running
    /// task and processes the payload stored
    #[tracing::instrument(skip(self))]
    pub async fn worker_run_operation_task(
        &self,
        operation_task: &OperationTask,
    ) -> AppResult<OperationTaskRun> {
        let di_container = self.app_state.clone().di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();

        operation_repository
            .create_operation_task_run(
                &operation_task.account_id,
                &operation_task.operation_id,
                &operation_task.id,
                operation_task.payload.0.clone(),
                None,
            )
            .await
    }

    /// Set result to an operation execution as succeeded
    #[tracing::instrument(skip(self, operation_task_run, data))]
    pub async fn worker_set_opertaion_task_run_success_result(
        &self,
        operation_task_run: &OperationTaskRun,
        data: HashMap<String, Value>,
    ) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();
        let transaction_queries_repository = di_container
            .resolve::<TransactionQueriesRepository>()
            .unwrap();

        let mut trx = transaction_queries_repository.start_transaction().await?;

        // Create the result
        let task_result = operation_repository
            .create_operation_task_result(
                &operation_task_run.account_id,
                &operation_task_run.task_id,
                &operation_task_run.id,
                data,
                Some(&mut trx),
            )
            .await?;
        println!("Created operation result");

        // Update the task
        operation_repository
            .update_operation_task(
                operation_task_run.task_id,
                Some(OperationTaskStatus::Succeeded),
                Some(&task_result.id),
                Some(&mut trx),
            )
            .await?;
        println!("Updated operation task");

        // Update the task run
        operation_repository
            .update_operation_task_run(
                operation_task_run.id,
                Some(OperationTaskRunStatus::Succeeded),
                None,
                Some(&mut trx),
            )
            .await?;
        println!("Updated task run");

        TransactionQueriesRepository::commit_transaction(trx).await?;

        Ok(())
    }

    /// Set the running task as failed
    /// Here may be we will have to implement an attempt counter
    /// The message provide will more informative with json format
    #[tracing::instrument(skip(self, operation_task_run))]
    pub async fn worker_set_opertaion_task_run_failed_result(
        &self,
        operation_task_run: &OperationTaskRun,
        message: String,
    ) -> AppResult<()> {
        let di_container = self.app_state.clone().di.clone();
        let operation_repository = di_container.resolve::<OperationRepository>().unwrap();
        let transaction_queries_repository = di_container
            .resolve::<TransactionQueriesRepository>()
            .unwrap();

        let mut trx = transaction_queries_repository.start_transaction().await?;

        // Update the task
        operation_repository
            .update_operation_task(
                operation_task_run.task_id,
                Some(OperationTaskStatus::Failed),
                None,
                Some(&mut trx),
            )
            .await?;

        // Update the task run
        operation_repository
            .update_operation_task_run(
                operation_task_run.id,
                Some(OperationTaskRunStatus::Failed),
                Some(message),
                Some(&mut trx),
            )
            .await?;

        TransactionQueriesRepository::commit_transaction(trx).await?;

        Ok(())
    }
    //-- [END] Worker
}
