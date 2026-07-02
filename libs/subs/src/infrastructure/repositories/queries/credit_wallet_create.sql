INSERT INTO credit_wallets (account_id, balance)
VALUES ($1, 0)
RETURNING 
    id,
    account_id,
    balance,
    created_at,
    updated_at;