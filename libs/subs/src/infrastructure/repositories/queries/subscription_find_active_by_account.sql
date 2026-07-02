SELECT *
FROM subscriptions
WHERE account_id = $1 AND status = 'active';