SELECT *
FROM operation_tasks
WHERE operation_id = $1
  AND status = $2
  AND created_at >= NOW() - INTERVAL '1 hours'
ORDER BY created_at ASC
LIMIT $3;

--- We will improve this