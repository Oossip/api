INSERT INTO subscriptions (
    account_id,
    plan_id,
    current_period_start,
    current_period_end,
    status
    )
VALUES ($1, $2, $3, $4, $5)
RETURNING
    id,
    account_id,
    plan_id,
    status,
    current_period_start,
    current_period_end,
    cancel_at_period_end,
    created_at,
    updated_at;