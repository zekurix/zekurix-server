use serde::{Deserialize, Serialize};

use crate::router::{Page, PaginationResponse};

use super::{Permission, Role, RoleId, RoleName, RoleSummary};

#[derive(Serialize)]
pub struct PermissionsResponse {
    permissions: Vec<Permission>,
}

impl From<Vec<Permission>> for PermissionsResponse {
    fn from(permissions: Vec<Permission>) -> Self {
        Self { permissions }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoleRequest {
    pub name: RoleName,
    pub permissions: Vec<Permission>,
}

#[derive(Serialize)]
pub struct RoleResponse {
    id: RoleId,
    name: RoleName,
    builtin: bool,
    permissions: Vec<Permission>,
}

impl From<Role> for RoleResponse {
    fn from(role: Role) -> Self {
        let (id, name, builtin, permissions) = role.into_parts();

        Self {
            id,
            name,
            builtin,
            permissions,
        }
    }
}

#[derive(Serialize)]
pub struct RolesResponse {
    roles: Vec<RoleResponse>,
    pagination: PaginationResponse,
}

impl From<Page<Role>> for RolesResponse {
    fn from(page: Page<Role>) -> Self {
        Self {
            roles: page.items.into_iter().map(Into::into).collect(),
            pagination: PaginationResponse::new(page.pagination, page.total),
        }
    }
}

#[derive(Serialize)]
pub struct RoleSummaryResponse {
    id: RoleId,
    name: RoleName,
}

impl From<RoleSummary> for RoleSummaryResponse {
    fn from(role: RoleSummary) -> Self {
        let (id, name) = role.into_parts();

        Self { id, name }
    }
}

#[derive(Serialize)]
pub struct RoleSummariesResponse {
    roles: Vec<RoleSummaryResponse>,
}

impl From<Vec<RoleSummary>> for RoleSummariesResponse {
    fn from(roles: Vec<RoleSummary>) -> Self {
        Self {
            roles: roles.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::router::Pagination;

    use super::*;

    #[test]
    fn should_convert_permissions_to_permissions_response() {
        let permissions = vec![Permission::RolesCreate, Permission::RolesRead];

        let response = PermissionsResponse::from(permissions.clone());

        assert_eq!(response.permissions, permissions);
    }

    #[test]
    fn should_convert_role_to_role_response() {
        let name = RoleName::new("admin").unwrap();
        let permissions = vec![Permission::RolesCreate, Permission::RolesRead];
        let role = Role::new(name.clone(), permissions.clone());
        let id = role.id();

        let response = RoleResponse::from(role);

        assert_eq!(response.id, id);
        assert_eq!(response.name, name);
        assert!(!response.builtin);
        assert_eq!(response.permissions, permissions);
    }

    #[test]
    fn should_convert_builtin_role_to_role_response() {
        let id = RoleId::new();
        let name = RoleName::new("super-admin").unwrap();
        let permissions = vec![Permission::RolesRead];
        let role = Role::from_parts(id, name.clone(), true, permissions.clone());

        let response = RoleResponse::from(role);

        assert_eq!(response.id, id);
        assert_eq!(response.name, name);
        assert!(response.builtin);
        assert_eq!(response.permissions, permissions);
    }

    #[test]
    fn should_deserialize_role_request() {
        let json = r#"{"name":"admin","permissions":["roles:create","roles:read"]}"#;

        let request: RoleRequest = serde_json::from_str(json).unwrap();

        assert_eq!(request.name, RoleName::new("admin").unwrap());
        assert_eq!(
            request.permissions,
            vec![Permission::RolesCreate, Permission::RolesRead]
        );
    }

    #[test]
    fn should_reject_unknown_fields_in_role_request() {
        let json = r#"{"name":"admin","permissions":["roles:create"],"unexpected":true}"#;

        let result: Result<RoleRequest, _> = serde_json::from_str(json);

        assert!(result.is_err());
    }

    #[test]
    fn should_convert_page_to_roles_response() {
        let roles = vec![
            Role::new(RoleName::new("admin").unwrap(), vec![Permission::RolesRead]),
            Role::new(
                RoleName::new("reader").unwrap(),
                vec![Permission::RolesRead],
            ),
        ];
        let expected_ids = roles.iter().map(Role::id).collect::<Vec<_>>();
        let pagination = Pagination {
            limit: 25,
            offset: 50,
        };

        let response = RolesResponse::from(Page::new(roles, pagination, 100));

        assert_eq!(
            response
                .roles
                .iter()
                .map(|role| role.id)
                .collect::<Vec<_>>(),
            expected_ids
        );
        assert!(response.roles.iter().all(|role| !role.builtin));
        assert_eq!(response.pagination.limit, 25);
        assert_eq!(response.pagination.offset, 50);
        assert_eq!(response.pagination.total, 100);
    }

    #[test]
    fn should_convert_role_summary_to_role_summary_response() {
        let name = RoleName::new("admin").unwrap();
        let role = RoleSummary::new(name.clone());
        let id = role.id();

        let response = RoleSummaryResponse::from(role);

        assert_eq!(response.id, id);
        assert_eq!(response.name, name);
    }

    #[test]
    fn should_convert_role_summaries_to_role_summary_responses() {
        let first_id = RoleId::new();
        let second_id = RoleId::new();
        let first_name = RoleName::new("admin").unwrap();
        let second_name = RoleName::new("reader").unwrap();

        let roles = vec![
            RoleSummary::from_parts(first_id, first_name.clone()),
            RoleSummary::from_parts(second_id, second_name.clone()),
        ];

        let response = RoleSummariesResponse::from(roles);

        assert_eq!(response.roles.len(), 2);
        assert_eq!(response.roles[0].id, first_id);
        assert_eq!(response.roles[0].name, first_name);
        assert_eq!(response.roles[1].id, second_id);
        assert_eq!(response.roles[1].name, second_name);
    }

    #[test]
    fn should_convert_empty_role_summaries_to_role_summary_responses() {
        let response = RoleSummariesResponse::from(vec![]);

        assert!(response.roles.is_empty());
    }
}
