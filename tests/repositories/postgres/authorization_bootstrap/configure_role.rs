use zekurix_server::{
    authorization::{AuthorizationBootstrapRepository, Permission, RoleName},
    error::Error,
};

use super::harness::TestHarness;

const ANYONE_ROLE_NAME: &str = "anyone";

#[tokio::test]
async fn should_configure_role_permissions() {
    // All requested permissions must be assigned to the role.
    let harness = TestHarness::new().await;
    let permissions = [Permission::UsersRead, Permission::RolesRead];

    let mut tx = harness.repository.begin().await.unwrap();
    tx.configure_role(RoleName::new(ANYONE_ROLE_NAME).unwrap(), &permissions)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let assigned_permissions = sqlx::query_scalar::<_, String>(
        r#"
        SELECT rp.permission
        FROM role_permissions AS rp
        INNER JOIN roles AS r ON r.id = rp.role_id
        WHERE r.name = $1
        ORDER BY rp.permission
        "#,
    )
    .bind(ANYONE_ROLE_NAME)
    .fetch_all(&harness.pool)
    .await
    .unwrap();

    assert_eq!(
        assigned_permissions,
        vec![
            Permission::RolesRead.as_str(),
            Permission::UsersRead.as_str(),
        ]
    );
}

#[tokio::test]
async fn should_succeed_when_role_permission_is_already_configured() {
    // Configuring an already assigned permission must succeed without creating
    // a duplicate assignment.
    let harness = TestHarness::new().await;
    let permissions = [Permission::UsersRead];

    let mut tx = harness.repository.begin().await.unwrap();

    tx.configure_role(RoleName::new(ANYONE_ROLE_NAME).unwrap(), &permissions)
        .await
        .unwrap();

    tx.configure_role(RoleName::new(ANYONE_ROLE_NAME).unwrap(), &permissions)
        .await
        .unwrap();

    tx.commit().await.unwrap();

    let assignment_count = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM role_permissions AS rp
        INNER JOIN roles AS r ON r.id = rp.role_id
        WHERE r.name = $1 AND rp.permission = $2
        "#,
    )
    .bind(ANYONE_ROLE_NAME)
    .bind(Permission::UsersRead.as_str())
    .fetch_one(&harness.pool)
    .await
    .unwrap();

    assert_eq!(assignment_count, 1);
}

#[tokio::test]
async fn should_fail_when_role_does_not_exist() {
    // Configuring permissions must fail when the requested role does not exist.
    let harness = TestHarness::new().await;

    let mut tx = harness.repository.begin().await.unwrap();

    let result = tx
        .configure_role(
            RoleName::new("missing-role").unwrap(),
            &[Permission::UsersRead],
        )
        .await;

    assert!(matches!(result, Err(Error::InternalError(_))));
}

#[tokio::test]
async fn should_rollback_configured_permissions_when_transaction_is_not_committed() {
    // Permissions configured within the transaction must not be persisted when
    // the transaction is dropped without being committed.
    let harness = TestHarness::new().await;

    let mut tx = harness.repository.begin().await.unwrap();
    tx.configure_role(
        RoleName::new(ANYONE_ROLE_NAME).unwrap(),
        &[Permission::UsersRead],
    )
    .await
    .unwrap();

    drop(tx);

    let permission_assigned = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS (
            SELECT 1
            FROM role_permissions AS rp
            INNER JOIN roles AS r ON r.id = rp.role_id
            WHERE r.name = $1 AND rp.permission = $2
        )
        "#,
    )
    .bind(ANYONE_ROLE_NAME)
    .bind(Permission::UsersRead.as_str())
    .fetch_one(&harness.pool)
    .await
    .unwrap();

    assert!(!permission_assigned);
}
