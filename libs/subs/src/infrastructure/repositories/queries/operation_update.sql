UPDATE operations
SET
    name        = COALESCE($2, name),
    description = COALESCE($3, description),
    cost        = COALESCE($4, cost)
WHERE id = $1
RETURNING *;