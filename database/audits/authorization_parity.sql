BEGIN TRANSACTION READ ONLY;

-- Returns aggregates only; no names, emails, or user-level identifiers.
WITH
user_role_counts AS (
    SELECT assignment.model_id, COUNT(DISTINCT assignment.role_id) AS role_count
    FROM model_has_roles AS assignment
    JOIN users ON users.id = assignment.model_id
    WHERE assignment.model_type = 'App\Models\User'
    GROUP BY assignment.model_id
),
user_direct_permission_counts AS (
    SELECT assignment.model_id, COUNT(DISTINCT assignment.permission_id) AS permission_count
    FROM model_has_permissions AS assignment
    JOIN users ON users.id = assignment.model_id
    WHERE assignment.model_type = 'App\Models\User'
    GROUP BY assignment.model_id
),
metrics AS (
    SELECT 'users_total' AS metric, COUNT(*)::bigint AS count FROM users
    UNION ALL
    SELECT 'users_with_role_assignment', COUNT(*)::bigint FROM user_role_counts
    UNION ALL
    SELECT 'users_without_role_assignment', COUNT(*)::bigint
    FROM users
    WHERE NOT EXISTS (
        SELECT 1 FROM model_has_roles AS assignment
        WHERE assignment.model_id = users.id AND assignment.model_type = 'App\Models\User'
    )
    UNION ALL
    SELECT 'users_with_multiple_roles', COUNT(*)::bigint FROM user_role_counts WHERE role_count > 1
    UNION ALL
    SELECT 'users_with_direct_permissions', COUNT(*)::bigint FROM user_direct_permission_counts
    UNION ALL
    SELECT 'direct_user_permission_assignments', COALESCE(SUM(permission_count), 0)::bigint
    FROM user_direct_permission_counts
    UNION ALL
    SELECT 'role_assignments_with_non_web_guard', COUNT(*)::bigint
    FROM model_has_roles AS assignment
    JOIN users ON users.id = assignment.model_id
    JOIN roles ON roles.id = assignment.role_id
    WHERE assignment.model_type = 'App\Models\User' AND roles.guard_name <> 'web'
    UNION ALL
    SELECT 'direct_permissions_with_non_web_guard', COUNT(*)::bigint
    FROM model_has_permissions AS assignment
    JOIN users ON users.id = assignment.model_id
    JOIN permissions ON permissions.id = assignment.permission_id
    WHERE assignment.model_type = 'App\Models\User' AND permissions.guard_name <> 'web'
    UNION ALL
    SELECT 'model_has_roles_type=' || model_type, COUNT(DISTINCT model_id)::bigint
    FROM model_has_roles GROUP BY model_type
    UNION ALL
    SELECT 'model_has_permissions_type=' || model_type, COUNT(DISTINCT model_id)::bigint
    FROM model_has_permissions GROUP BY model_type
    UNION ALL
    SELECT 'role_assignment=' || roles.name || ';guard=' || roles.guard_name,
           COUNT(DISTINCT assignment.model_id)::bigint
    FROM model_has_roles AS assignment
    JOIN roles ON roles.id = assignment.role_id
    WHERE assignment.model_type = 'App\Models\User'
    GROUP BY roles.name, roles.guard_name
    UNION ALL
    SELECT 'permission_guard=' || guard_name, COUNT(*)::bigint
    FROM permissions GROUP BY guard_name
)
SELECT metric, count
FROM metrics
ORDER BY metric;

COMMIT;
