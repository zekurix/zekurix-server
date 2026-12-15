use zekurix_server::error::Error;
use zekurix_server::group::{Group, GroupId, GroupRepository, MemberId};
use zekurix_server::user::UserRepository;

use crate::repositories::postgres::fixtures::user_with_identity;

use super::harness::TestHarness;

#[tokio::test]
async fn should_delete_group() {
    // Delete an existing group.
    // Verify that it is removed from PostgreSQL.
    let harness = TestHarness::new().await;
    let group = Group::default();

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();
    harness.repository.delete_group(group.id()).await.unwrap();

    let result = harness.repository.get_group(group.id()).await;

    assert!(matches!(
        result,
        Err(Error::GroupNotFound(id)) if id == group.id()
    ));
}

#[tokio::test]
async fn should_reject_unknown_group() {
    // Delete a nonexistent group.
    // Verify that GroupNotFound is returned.
    let harness = TestHarness::new().await;
    let id = GroupId::new();

    let result = harness.repository.delete_group(id).await;

    assert!(matches!(
        result,
        Err(Error::GroupNotFound(missing)) if missing == id
    ));
}

#[tokio::test]
async fn should_delete_group_memberships() {
    // Delete a group containing users and nested groups.
    // Verify that its membership associations are removed.
    let harness = TestHarness::new().await;
    let parent = Group::default();
    let child = Group::default();
    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .repository
        .create_group(parent.clone())
        .await
        .unwrap();
    harness
        .repository
        .create_group(child.clone())
        .await
        .unwrap();
    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(parent.id(), MemberId::User(user.id))
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(parent.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    harness.repository.delete_group(parent.id()).await.unwrap();

    let count =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM group_members WHERE group_id = $1")
            .bind(parent.id())
            .fetch_one(&harness.pool)
            .await
            .unwrap();

    assert_eq!(count, 0);
}

#[tokio::test]
async fn should_remove_group_from_parent_groups() {
    // Delete a group referenced as a member of another group.
    // Verify that the parent membership association is removed.
    let harness = TestHarness::new().await;
    let parent = Group::default();
    let child = Group::default();

    harness
        .repository
        .create_group(parent.clone())
        .await
        .unwrap();
    harness
        .repository
        .create_group(child.clone())
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(parent.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    harness.repository.delete_group(child.id()).await.unwrap();

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert!(retrieved.members().is_empty());
}

#[tokio::test]
async fn should_preserve_nested_groups_when_deleting_parent() {
    // Delete a parent group containing nested groups.
    // Verify that the nested groups themselves still exist.
    let harness = TestHarness::new().await;
    let parent = Group::default();
    let child = Group::default();

    harness
        .repository
        .create_group(parent.clone())
        .await
        .unwrap();
    harness
        .repository
        .create_group(child.clone())
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(parent.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    harness.repository.delete_group(parent.id()).await.unwrap();

    let retrieved = harness.repository.get_group(child.id()).await.unwrap();

    assert_eq!(retrieved, child);
}

#[tokio::test]
async fn should_preserve_users_when_deleting_group() {
    // Delete a group containing users.
    // Verify that the users themselves still exist.
    let harness = TestHarness::new().await;
    let group = Group::default();
    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();
    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(group.id(), MemberId::User(user.id))
        .await
        .unwrap();

    harness.repository.delete_group(group.id()).await.unwrap();

    let exists = sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
        .bind(user.id)
        .fetch_one(&harness.pool)
        .await
        .unwrap();

    assert!(exists);
}

#[tokio::test]
async fn should_delete_group_with_multiple_parents() {
    // Delete a group referenced by multiple parent groups.
    // Verify that all incoming memberships are removed.
    // Verify that the parent groups remain unchanged.
    let harness = TestHarness::new().await;
    let parent1 = Group::default();
    let parent2 = Group::default();
    let child = Group::default();

    for group in [&parent1, &parent2, &child] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    harness
        .repository
        .add_member_to_group(parent1.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(parent2.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    harness.repository.delete_group(child.id()).await.unwrap();

    let retrieved1 = harness.repository.get_group(parent1.id()).await.unwrap();
    let retrieved2 = harness.repository.get_group(parent2.id()).await.unwrap();

    assert_eq!(retrieved1, parent1);
    assert_eq!(retrieved2, parent2);
}
