 UPDATE plans
SET
    name = COALESCE($2, name),
    monthly_price_cents = COALESCE($3, monthly_price_cents),
    monthly_credits = COALESCE($4, monthly_credits)
    is_active = COALESCE($5, is_active)
    WHERE id = $1
RETURNING
    id,
    name,
    monthly_price_cents,
    monthly_credits,
    is_active,
    created_at,
    updated_at;