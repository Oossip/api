SELECT ARRAY_AGG(r.name ORDER BY r.name) AS roles
FROM roles r
JOIN user_roles ur ON ur.role_id = r.id
WHERE ur.user_id = $1;
