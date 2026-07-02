SELECT * FROM payments
WHERE subscription_id = $1 AND status = $2
ORDER BY created_at DESC
LIMIT 1;
