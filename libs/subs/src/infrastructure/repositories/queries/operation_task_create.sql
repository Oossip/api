INSERT INTO operation_tasks (
    account_id,
    operation_id,
    cost,
    payload
)
VALUES ($1, $2, $3, $4)
RETURNING *;
