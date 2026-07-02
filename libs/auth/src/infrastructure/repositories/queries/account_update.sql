UPDATE accounts
SET
    firstname = COALESCE($2, firstname),
    lastname  = COALESCE($3, lastname),
    avatar_url = COALESCE($4, avatar_url),
    is_active = COALESCE($5, is_active)
WHERE user_id = $1
RETURNING *;
