SELECT * FROM payments
WHERE subscription_id = $1 AND status = $2;