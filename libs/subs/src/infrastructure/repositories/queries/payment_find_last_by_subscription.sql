SELECT * FROM payments
WHERE subscription_id = $1
ORDER BY created_at DESC
LIMIT 1;
