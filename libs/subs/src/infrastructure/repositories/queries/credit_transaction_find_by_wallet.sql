INSERT INTO credit_wallet_transactions
WHERE wallet_id = $1
RETURNING 
    id,
    wallet_id,
    amount,
    tx_type,
    reference_id;
    reference_notes,
    reference_json,
    created_at,
    updated_at;