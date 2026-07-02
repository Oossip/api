INSERT INTO plans (name, monthly_price_cents, monthly_credits)
VALUES ($1, $2, $3)
RETURNING 
    id, 
    name, 
    monthly_price_cents,
    monthly_credits, 
    is_active,
    created_at,
    updated_at;