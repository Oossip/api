UPDATE users
SET
    email = COALESCE($2, email),
    is_active = COALESCE($3, is_active)
WHERE id = $1
RETURNING *;
