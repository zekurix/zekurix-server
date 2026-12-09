use std::sync::Arc;

use tokio::sync::Barrier;

use zekurix_server::{
    authorization::{AuthorizationRepository, Role, RoleId, RoleName},
    error::Error,
    user::{UserId, UserRepository},
};

use crate::repositories::postgres::fixtures::user_with_identity;

use super::harness::TestHarness;

#[tokio::test]
async fn should_unassign_role_from_user() {
    // Assign a role to a user, unassign it, and verify that the user-role
    // association is removed.
    let harness = TestHarness::new().await;

    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    let role = Role::new(RoleName::new("test-role").unwrap(), vec![]);
    let role_id = role.id();

    harness.repository.create_role(role).await.unwrap();

    harness
        .repository
        .assign_role_to_user(user.id, role_id)
        .await
        .unwrap();

    harness
        .repository
        .unassign_role_from_user(user.id, role_id, harness.super_admin_role_id)
        .await
        .unwrap();

    let association_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM user_roles WHERE user_id = $1 AND role_id = $2",
    )
    .bind(user.id)
    .bind(role_id)
    .fetch_one(&harness.pool)
    .await
    .unwrap();

    assert_eq!(association_count, 0);
}

#[tokio::test]
async fn should_be_idempotent_when_role_is_not_assigned() {
    // Unassign a role that is not assigned to the existing user and verify that
    // the operation succeeds and no association exists.
    let harness = TestHarness::new().await;

    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    let role = Role::new(RoleName::new("test-role").unwrap(), vec![]);
    let role_id = role.id();

    harness.repository.create_role(role).await.unwrap();

    harness
        .repository
        .unassign_role_from_user(user.id, role_id, harness.super_admin_role_id)
        .await
        .unwrap();

    let association_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM user_roles WHERE user_id = $1 AND role_id = $2",
    )
    .bind(user.id)
    .bind(role_id)
    .fetch_one(&harness.pool)
    .await
    .unwrap();

    assert_eq!(association_count, 0);
}

#[tokio::test]
async fn should_reject_unknown_user() {
    // Unassign an existing role from a non-existing user and verify that
    // UserNotFound is returned.
    let harness = TestHarness::new().await;

    let user_id = UserId::new();

    let role = Role::new(RoleName::new("test-role").unwrap(), vec![]);
    let role_id = role.id();

    harness.repository.create_role(role).await.unwrap();

    let error = harness
        .repository
        .unassign_role_from_user(user_id, role_id, harness.super_admin_role_id)
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        Error::UserNotFound(error_id) if error_id == user_id
    ));
}

#[tokio::test]
async fn should_reject_unknown_role() {
    // Unassign a non-existing role from an existing user and verify that
    // RoleNotFound is returned.
    let harness = TestHarness::new().await;

    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    let role_id = RoleId::new();

    let error = harness
        .repository
        .unassign_role_from_user(user.id, role_id, harness.super_admin_role_id)
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        Error::RoleNotFound(error_id) if error_id == role_id
    ));
}

#[tokio::test]
async fn should_reject_unassigning_last_super_admin() {
    // Attempt to unassign the last super-admin and verify that the
    // assignment is preserved.
    let harness = TestHarness::new().await;

    let (user, identity) = user_with_identity("test-issuer", "test-subject");
    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    harness
        .repository
        .assign_role_to_user(user.id, harness.super_admin_role_id)
        .await
        .unwrap();

    let error = harness
        .repository
        .unassign_role_from_user(
            user.id,
            harness.super_admin_role_id,
            harness.super_admin_role_id,
        )
        .await
        .unwrap_err();

    assert!(matches!(error, Error::CannotRemoveLastSuperAdmin));

    let association_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM user_roles WHERE user_id = $1 AND role_id = $2",
    )
    .bind(user.id)
    .bind(harness.super_admin_role_id)
    .fetch_one(&harness.pool)
    .await
    .unwrap();

    assert_eq!(association_count, 1);
}

#[tokio::test]
async fn should_unassign_super_admin_when_another_exists() {
    // Unassign one of two super-admins and verify that the other
    // retains the role.
    let harness = TestHarness::new().await;

    let (user1, identity1) = user_with_identity("test-issuer", "subject-1");
    let (user2, identity2) = user_with_identity("test-issuer", "subject-2");

    harness
        .user_repository
        .create(user1.clone(), identity1)
        .await
        .unwrap();

    harness
        .user_repository
        .create(user2.clone(), identity2)
        .await
        .unwrap();

    for user_id in [user1.id, user2.id] {
        harness
            .repository
            .assign_role_to_user(user_id, harness.super_admin_role_id)
            .await
            .unwrap();
    }

    harness
        .repository
        .unassign_role_from_user(
            user1.id,
            harness.super_admin_role_id,
            harness.super_admin_role_id,
        )
        .await
        .unwrap();

    let remaining =
        sqlx::query_scalar::<_, UserId>("SELECT user_id FROM user_roles WHERE role_id = $1")
            .bind(harness.super_admin_role_id)
            .fetch_all(&harness.pool)
            .await
            .unwrap();

    assert_eq!(remaining, vec![user2.id]);
}

#[tokio::test]
async fn should_be_idempotent_when_super_admin_is_not_assigned() {
    // Unassign the super-admin role from a user who does not have it
    // and verify that the last super-admin retains the role.
    let harness = TestHarness::new().await;

    let (user1, identity1) = user_with_identity("test-issuer", "subject-1");
    let (user2, identity2) = user_with_identity("test-issuer", "subject-2");

    harness
        .user_repository
        .create(user1.clone(), identity1)
        .await
        .unwrap();

    harness
        .user_repository
        .create(user2.clone(), identity2)
        .await
        .unwrap();

    harness
        .repository
        .assign_role_to_user(user1.id, harness.super_admin_role_id)
        .await
        .unwrap();

    harness
        .repository
        .unassign_role_from_user(
            user2.id,
            harness.super_admin_role_id,
            harness.super_admin_role_id,
        )
        .await
        .unwrap();

    let remaining =
        sqlx::query_scalar::<_, UserId>("SELECT user_id FROM user_roles WHERE role_id = $1")
            .bind(harness.super_admin_role_id)
            .fetch_all(&harness.pool)
            .await
            .unwrap();

    assert_eq!(remaining, vec![user1.id]);
}

#[tokio::test]
async fn should_preserve_last_super_admin_when_unassigning_concurrently() {
    // Concurrently unassign two super-admins and verify that exactly one
    // operation succeeds while the last super-admin is preserved.
    // Repeat the scenario to increase the chance of detecting race conditions.
    for iteration in 0..20 {
        let harness = TestHarness::new().await;
        let super_admin_role_id = harness.super_admin_role_id;

        let (user1, identity1) = user_with_identity("test-issuer", "subject-1");
        let (user2, identity2) = user_with_identity("test-issuer", "subject-2");

        harness
            .user_repository
            .create(user1.clone(), identity1)
            .await
            .unwrap();

        harness
            .user_repository
            .create(user2.clone(), identity2)
            .await
            .unwrap();

        for user_id in [user1.id, user2.id] {
            harness
                .repository
                .assign_role_to_user(user_id, super_admin_role_id)
                .await
                .unwrap();
        }

        let barrier = Arc::new(Barrier::new(2));

        let repository1 = zekurix_server::authorization::PostgresAuthorizationRepository::new(
            harness.pool.clone(),
        );
        let repository2 = zekurix_server::authorization::PostgresAuthorizationRepository::new(
            harness.pool.clone(),
        );

        let barrier1 = barrier.clone();
        let barrier2 = barrier.clone();

        let task1 = tokio::spawn(async move {
            barrier1.wait().await;

            repository1
                .unassign_role_from_user(user1.id, super_admin_role_id, super_admin_role_id)
                .await
        });

        let task2 = tokio::spawn(async move {
            barrier2.wait().await;

            repository2
                .unassign_role_from_user(user2.id, super_admin_role_id, super_admin_role_id)
                .await
        });

        let (result1, result2) = tokio::join!(task1, task2);

        let result1 = result1.unwrap();
        let result2 = result2.unwrap();

        assert!(
            matches!(
                (&result1, &result2),
                (Ok(()), Err(Error::CannotRemoveLastSuperAdmin))
                    | (Err(Error::CannotRemoveLastSuperAdmin), Ok(()))
            ),
            "unexpected concurrent unassignment results at iteration {iteration}: \
                 result1={result1:?}, result2={result2:?}"
        );

        let remaining =
            sqlx::query_scalar::<_, UserId>("SELECT user_id FROM user_roles WHERE role_id = $1")
                .bind(super_admin_role_id)
                .fetch_all(&harness.pool)
                .await
                .unwrap();

        assert_eq!(
            remaining.len(),
            1,
            "expected exactly one super-admin at iteration {iteration}"
        );

        assert!(
            remaining[0] == user1.id || remaining[0] == user2.id,
            "unexpected remaining super-admin at iteration {iteration}"
        );
    }
}
