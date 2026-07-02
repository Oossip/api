UPDATE operation_tasks
SET
    status     = COALESCE($2, status),
    result_id     = COALESCE($3, result_id)
WHERE id = $1
RETURNING *;
