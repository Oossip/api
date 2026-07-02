INSERT INTO operations (
    name,
    description,
    lookup_key,
    cost
)
VALUES ($1, $2, $3, $4)
RETURNING *;