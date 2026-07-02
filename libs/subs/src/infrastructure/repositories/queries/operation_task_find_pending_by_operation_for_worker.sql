WITH tasks AS (
    SELECT *
    FROM operation_tasks
    WHERE operation_id = $2
      AND status = 'pending'
      AND (claimed_at IS NULL OR claimed_at < NOW() - INTERVAL '20 seconds')
    ORDER BY created_at ASC
    FOR UPDATE SKIP LOCKED
    LIMIT $1
)
UPDATE operation_tasks
SET claimed_at = NOW(), status = 'processing'
FROM tasks
WHERE operation_tasks.id = tasks.id
RETURNING operation_tasks.*;