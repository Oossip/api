UPDATE operation_task_results
SET
    data       = $2,
WHERE id = $1
RETURNING *;
