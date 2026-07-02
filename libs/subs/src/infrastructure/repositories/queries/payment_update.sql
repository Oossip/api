UPDATE payments
SET
    amount_cents = COALESCE($2, amount_cents),
    currency = COALESCE($3, currency),
    credits_granted = COALESCE($4, credits_granted),
    provider = COALESCE($5, provider),
    provider_payment_id = COALESCE($6, provider_payment_id),
    status = COALESCE($7, status)
WHERE id = $1
RETURNING
    id,
    account_id,
    subscription_id,
    amount_cents,
    currency,
    credits_granted,
    provider,
    provider_payment_id,
    status,
    created_at,
    updated_at;