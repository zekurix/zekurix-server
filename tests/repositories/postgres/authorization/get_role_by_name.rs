use zekurix_server::{
    authorization::{AuthorizationRepository, Permission, Role, RoleName},
    error::Error,
};

use super::harness::TestHarness;

#[tokio::test]
async fn should_get_role_by_name_with_permissions_ordered_by_name() {
    // Persist a role with multiple permissions and verify that get_role_by_name
    // returns the expected role with its permissions ordered by permission name.
    let harness = TestHarness::new().await;

    let name = RoleName::new("test-role").unwrap();
    let role = Role::new(
        name.clone(),
        vec![
            Permission::RolesUpdate,
            Permission::RolesCreate,
            Permission::RolesRead,
        ],
    );
    let role_id = role.id();

    harness.repository.create_role(role).await.unwrap();

    let found = harness.repository.get_role_by_name(&name).await.unwrap();

    assert_eq!(found.id(), role_id);
    assert_eq!(found.name(), &name);
    assert!(!found.builtin());
    assert_eq!(
        found.permissions(),
        &[
            Permission::RolesCreate,
            Permission::RolesRead,
            Permission::RolesUpdate,
        ]
    );
}

#[tokio::test]
async fn should_get_role_by_name_without_permissions() {
    // Persist a role without permissions and verify that get_role_by_name
    // returns it with an empty permissions collection.
    let harness = TestHarness::new().await;

    let name = RoleName::new("test-role").unwrap();
    let role = Role::new(name.clone(), vec![]);
    let role_id = role.id();

    harness.repository.create_role(role).await.unwrap();

    let found = harness.repository.get_role_by_name(&name).await.unwrap();

    assert_eq!(found.id(), role_id);
    assert_eq!(found.name(), &name);
    assert!(!found.builtin());
    assert!(found.permissions().is_empty());
}

#[tokio::test]
async fn should_get_builtin_role_by_name() {
    // Retrieve a builtin role created by the database migration and verify
    // that its builtin flag is correctly restored.
    let harness = TestHarness::new().await;

    let name = RoleName::new("anyone").unwrap();

    let found = harness.repository.get_role_by_name(&name).await.unwrap();

    assert_eq!(found.name(), &name);
    assert!(found.builtin());
}

#[tokio::test]
async fn should_reject_unknown_role_name() {
    // Look up a non-existing role name and verify that an internal error is returned.
    let harness = TestHarness::new().await;

    let name = RoleName::new("unknown-role").unwrap();

    let error = harness
        .repository
        .get_role_by_name(&name)
        .await
        .unwrap_err();

    assert!(matches!(error, Error::InternalError(_)));
}
