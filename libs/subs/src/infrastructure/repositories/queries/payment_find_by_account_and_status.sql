SELECT * FROM payments
WHERE account_id = $1 AND status = $2;