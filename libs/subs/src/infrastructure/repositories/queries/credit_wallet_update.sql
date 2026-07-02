 UPDATE credit_wallets
SET
    balance = COALESCE($2, balance)
    WHERE id = $1
RETURNING
    id,
    account_id,
    balance,
    created_at,
    updated_at;