INSERT INTO credit_wallet_transactions (wallet_id, amount, tx_type, reference_id, reference_notes)
VALUES ($1, $2, $3, $4, $5)
RETURNING 
    id,
    wallet_id,
    amount,
    tx_type,
    reference_id,
    reference_notes,
    reference_json,
    created_at,
    updated_at;