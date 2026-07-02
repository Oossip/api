INSERT INTO payments(
    account_id,
    subscription_id,
    amount_cents,
    currency,
    credits_granted,
    provider,
    provider_payment_id,
    status
)
VALUES ($1, COALESCE($2, NULL), $3, $4, $5, $6, $7, $8)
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