INSERT INTO users (
    email,
    password_hash,
    is_active
)
VALUES (
    $1, -- email
    $2, -- password_hash
    FALSE
)
RETURNING
    id,
    email,
    password_hash,
    is_active,
    created_at,
    updated_at;
