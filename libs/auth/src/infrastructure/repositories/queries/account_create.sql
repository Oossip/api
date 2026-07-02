WITH new_account AS (
    INSERT INTO accounts (
        user_id,
        avatar_url,
        firstname,
        lastname
    )
    VALUES ($1, $2, $3, $4)
    RETURNING
        id,
        user_id,
        avatar_url,
        firstname,
        lastname,
        is_active,
        created_at,
        updated_at
),
user_role AS (
    SELECT id
    FROM roles
    WHERE name = 'user'
)
INSERT INTO user_roles (user_id, role_id)
SELECT
    new_account.user_id,
    user_role.id
FROM new_account, user_role
RETURNING
    (SELECT id FROM new_account)        AS id,
    (SELECT user_id FROM new_account)   AS user_id,
    (SELECT avatar_url FROM new_account) AS avatar_url,
    (SELECT firstname FROM new_account) AS firstname,
    (SELECT lastname FROM new_account)  AS lastname,
    (SELECT is_active FROM new_account) AS is_active,
    (SELECT created_at FROM new_account) AS created_at,
    (SELECT updated_at FROM new_account) AS updated_at;
