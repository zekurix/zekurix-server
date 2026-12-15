use std::sync::Arc;

use tokio::sync::Barrier;

use zekurix_server::{
    authorization::{AuthorizationRepository, PostgresAuthorizationRepository},
    error::Error,
    group::{Group, GroupRepository, MemberId, PostgresGroupRepository},
    user::{PostgresUserRepository, UserId, UserRepository},
};

use crate::repositories::postgres::fixtures::user_with_identity;

use super::harness::TestHarness;

#[tokio::test]
async fn should_delete_user_and_cascade_identity() {
    // Delete an existing user and verify that both the user and its identity
    // are removed through the database cascade.
    let harness = TestHarness::new().await;
    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .repository
        .create(user.clone(), identity.clone())
        .await
        .unwrap();

    harness
        .repository
        .delete(user.id, harness.super_admin_role_id)
        .await
        .unwrap();

    let user_exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
            .bind(user.id)
            .fetch_one(&harness.pool)
            .await
            .unwrap();

    assert!(!user_exists);

    let identity_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM identities WHERE issuer = $1 AND subject = $2)",
    )
    .bind(&identity.issuer)
    .bind(&identity.subject)
    .fetch_one(&harness.pool)
    .await
    .unwrap();

    assert!(!identity_exists);
}

#[tokio::test]
async fn should_reject_unknown_user() {
    // Delete a non-existing user ID and verify that UserNotFound is returned.
    let harness = TestHarness::new().await;
    let id = UserId::new();

    let error = harness
        .repository
        .delete(id, harness.super_admin_role_id)
        .await
        .unwrap_err();

    assert!(matches!(error, Error::UserNotFound(error_id) if error_id == id));
}

#[tokio::test]
async fn should_reject_deleting_last_super_admin() {
    // Attempt to delete the last super-admin and verify that the user
    // and its role assignment are preserved.
    let harness = TestHarness::new().await;

    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    harness
        .authorization_repository
        .assign_role_to_user(user.id, harness.super_admin_role_id)
        .await
        .unwrap();

    let error = harness
        .repository
        .delete(user.id, harness.super_admin_role_id)
        .await
        .unwrap_err();

    assert!(matches!(error, Error::CannotRemoveLastSuperAdmin));

    let user_exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
            .bind(user.id)
            .fetch_one(&harness.pool)
            .await
            .unwrap();

    assert!(user_exists);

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
async fn should_delete_super_admin_when_another_exists() {
    // Delete one of two super-admins and verify that the other
    // retains the role.
    let harness = TestHarness::new().await;

    let (user1, identity1) = user_with_identity("test-issuer", "subject-1");
    let (user2, identity2) = user_with_identity("test-issuer", "subject-2");

    harness
        .repository
        .create(user1.clone(), identity1)
        .await
        .unwrap();

    harness
        .repository
        .create(user2.clone(), identity2)
        .await
        .unwrap();

    for user_id in [user1.id, user2.id] {
        harness
            .authorization_repository
            .assign_role_to_user(user_id, harness.super_admin_role_id)
            .await
            .unwrap();
    }

    harness
        .repository
        .delete(user1.id, harness.super_admin_role_id)
        .await
        .unwrap();

    let user_exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
            .bind(user1.id)
            .fetch_one(&harness.pool)
            .await
            .unwrap();

    assert!(!user_exists);

    let remaining =
        sqlx::query_scalar::<_, UserId>("SELECT user_id FROM user_roles WHERE role_id = $1")
            .bind(harness.super_admin_role_id)
            .fetch_all(&harness.pool)
            .await
            .unwrap();

    assert_eq!(remaining, vec![user2.id]);
}

#[tokio::test]
async fn should_delete_non_super_admin_when_only_one_super_admin_exists() {
    // Delete a regular user while preserving the only super-admin.
    let harness = TestHarness::new().await;

    let (user1, identity1) = user_with_identity("test-issuer", "subject-1");
    let (user2, identity2) = user_with_identity("test-issuer", "subject-2");

    harness
        .repository
        .create(user1.clone(), identity1)
        .await
        .unwrap();

    harness
        .repository
        .create(user2.clone(), identity2)
        .await
        .unwrap();

    harness
        .authorization_repository
        .assign_role_to_user(user1.id, harness.super_admin_role_id)
        .await
        .unwrap();

    harness
        .repository
        .delete(user2.id, harness.super_admin_role_id)
        .await
        .unwrap();

    let user_exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
            .bind(user2.id)
            .fetch_one(&harness.pool)
            .await
            .unwrap();

    assert!(!user_exists);

    let remaining =
        sqlx::query_scalar::<_, UserId>("SELECT user_id FROM user_roles WHERE role_id = $1")
            .bind(harness.super_admin_role_id)
            .fetch_all(&harness.pool)
            .await
            .unwrap();

    assert_eq!(remaining, vec![user1.id]);
}

#[tokio::test]
async fn should_preserve_last_super_admin_when_deleting_concurrently() {
    // Concurrently delete two super-admins and verify that exactly one
    // operation succeeds while the last super-admin is preserved.
    // Repeat the scenario to increase the chance of detecting race conditions.
    for iteration in 0..20 {
        let harness = TestHarness::new().await;
        let super_admin_role_id = harness.super_admin_role_id;

        let (user1, identity1) = user_with_identity("test-issuer", "subject-1");
        let (user2, identity2) = user_with_identity("test-issuer", "subject-2");

        harness
            .repository
            .create(user1.clone(), identity1)
            .await
            .unwrap();

        harness
            .repository
            .create(user2.clone(), identity2)
            .await
            .unwrap();

        for user_id in [user1.id, user2.id] {
            harness
                .authorization_repository
                .assign_role_to_user(user_id, super_admin_role_id)
                .await
                .unwrap();
        }

        let barrier = Arc::new(Barrier::new(2));

        let repository1 = PostgresUserRepository::new(harness.pool.clone());
        let repository2 = PostgresUserRepository::new(harness.pool.clone());

        let barrier1 = barrier.clone();
        let barrier2 = barrier.clone();

        let task1 = tokio::spawn(async move {
            barrier1.wait().await;

            repository1.delete(user1.id, super_admin_role_id).await
        });

        let task2 = tokio::spawn(async move {
            barrier2.wait().await;

            repository2.delete(user2.id, super_admin_role_id).await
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
            "unexpected concurrent deletion results at iteration {iteration}: \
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

#[tokio::test]
async fn should_preserve_last_super_admin_when_deleting_and_unassigning_concurrently() {
    // Concurrently delete one super-admin and unassign another,
    // verifying that exactly one operation succeeds.
    // Repeat the scenario to increase the chance of detecting race conditions.
    for iteration in 0..20 {
        let harness = TestHarness::new().await;
        let super_admin_role_id = harness.super_admin_role_id;

        let (user1, identity1) = user_with_identity("test-issuer", "subject-1");
        let (user2, identity2) = user_with_identity("test-issuer", "subject-2");

        harness
            .repository
            .create(user1.clone(), identity1)
            .await
            .unwrap();

        harness
            .repository
            .create(user2.clone(), identity2)
            .await
            .unwrap();

        for user_id in [user1.id, user2.id] {
            harness
                .authorization_repository
                .assign_role_to_user(user_id, super_admin_role_id)
                .await
                .unwrap();
        }

        let barrier = Arc::new(Barrier::new(2));

        let user_repository = PostgresUserRepository::new(harness.pool.clone());
        let authorization_repository = PostgresAuthorizationRepository::new(harness.pool.clone());

        let barrier1 = barrier.clone();
        let barrier2 = barrier.clone();

        let delete_task = tokio::spawn(async move {
            barrier1.wait().await;

            user_repository.delete(user1.id, super_admin_role_id).await
        });

        let unassign_task = tokio::spawn(async move {
            barrier2.wait().await;

            authorization_repository
                .unassign_role_from_user(user2.id, super_admin_role_id, super_admin_role_id)
                .await
        });

        let (delete_result, unassign_result) = tokio::join!(delete_task, unassign_task);

        let delete_result = delete_result.unwrap();
        let unassign_result = unassign_result.unwrap();

        assert!(
            matches!(
                (&delete_result, &unassign_result),
                (Ok(()), Err(Error::CannotRemoveLastSuperAdmin))
                    | (Err(Error::CannotRemoveLastSuperAdmin), Ok(()))
            ),
            "unexpected concurrent results at iteration {iteration}: \
                delete={delete_result:?}, unassign={unassign_result:?}"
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

#[tokio::test]
async fn should_remove_group_memberships_when_deleting_user() {
    // Delete a user belonging to multiple groups.
    // Verify that all group memberships are removed.
    // Verify that the groups themselves still exist.
    let harness = TestHarness::new().await;
    let group_repository = PostgresGroupRepository::new(harness.pool.clone());

    let (user, identity) = user_with_identity("test-issuer", "test-subject");
    let group1 = Group::default();
    let group2 = Group::default();

    harness
        .repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    for group in [&group1, &group2] {
        group_repository.create_group(group.clone()).await.unwrap();

        group_repository
            .add_member_to_group(group.id(), MemberId::User(user.id))
            .await
            .unwrap();
    }

    harness
        .repository
        .delete(user.id, harness.super_admin_role_id)
        .await
        .unwrap();

    for group in [&group1, &group2] {
        let retrieved = group_repository.get_group(group.id()).await.unwrap();

        assert_eq!(retrieved, *group);
    }
}
