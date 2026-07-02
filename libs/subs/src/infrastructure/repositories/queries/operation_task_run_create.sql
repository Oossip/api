INSERT INTO operation_task_runs (
    account_id,
    operation_id,
    task_id,
    payload
)
VALUES ($1, $2, $3, $4)
RETURNING *;
