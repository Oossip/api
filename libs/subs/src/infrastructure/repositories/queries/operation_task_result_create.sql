INSERT INTO operation_task_results (
    account_id,
    task_id,
    task_run_id,
    data
)
VALUES ($1, $2, $3, $4)
RETURNING *;
