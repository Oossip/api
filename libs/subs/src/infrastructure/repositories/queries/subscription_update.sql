 UPDATE subscriptions
 SET
    status = COALESCE($2, status),
    current_period_start = COALESCE($3, current_period_start),
    current_period_end = COALESCE($4, current_period_end),
    cancel_at_period_end = COALESCE($5, cancel_at_period_end)
WHERE id = $1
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