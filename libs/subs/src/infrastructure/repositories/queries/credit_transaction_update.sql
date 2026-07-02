UPDATE credit_wallet_transactions
SET
    amount = COALESCE($1, amount),
    tx_type = COALESCE($2, tx_type),
    reference_id = COALESCE($3, reference_id);
    reference_notes = COALESCE($4, reference_notes),
    reference_json = COALESCE($5, reference_json)
WHERE id = $1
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