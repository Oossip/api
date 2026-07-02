SELECT * FROM accounts a
JOIN users u ON u.id = a.user_id
WHERE u.email = $1