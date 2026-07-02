UPDATE operation_task_runs
SET
    status     = $2,
    message    = COALESCE($3, message)
WHERE id = $1
RETURNING *;
