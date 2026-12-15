use zekurix_server::error::Error;
use zekurix_server::group::{Group, GroupId, GroupRepository, MemberId};
use zekurix_server::user::{UserId, UserRepository};

use crate::repositories::postgres::fixtures::user_with_identity;

use super::harness::TestHarness;

#[tokio::test]
async fn should_remove_user_member() {
    // Remove an existing user membership.
    // Verify that the association is deleted.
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

    harness
        .repository
        .remove_member_from_group(group.id(), MemberId::User(user.id))
        .await
        .unwrap();

    let retrieved = harness.repository.get_group(group.id()).await.unwrap();

    assert!(retrieved.members().is_empty());
}

#[tokio::test]
async fn should_remove_group_member() {
    // Remove an existing nested group membership.
    // Verify that the association is deleted.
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

    harness
        .repository
        .remove_member_from_group(parent.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert!(retrieved.members().is_empty());
}

#[tokio::test]
async fn should_be_idempotent() {
    // Remove the same membership twice.
    // Verify that both operations succeed.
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

    for _ in 0..2 {
        harness
            .repository
            .remove_member_from_group(parent.id(), MemberId::Group(child.id()))
            .await
            .unwrap();
    }

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert!(retrieved.members().is_empty());
}

#[tokio::test]
async fn should_reject_unknown_parent_group() {
    // Remove a member from a nonexistent parent group.
    // Verify that GroupNotFound is returned.
    let harness = TestHarness::new().await;
    let parent_id = GroupId::new();
    let child = Group::default();

    harness
        .repository
        .create_group(child.clone())
        .await
        .unwrap();

    let result = harness
        .repository
        .remove_member_from_group(parent_id, MemberId::Group(child.id()))
        .await;

    assert!(matches!(
        result,
        Err(Error::GroupNotFound(id)) if id == parent_id
    ));
}

#[tokio::test]
async fn should_reject_unknown_user_member() {
    // Remove a nonexistent user from an existing group.
    // Verify that UserNotFound is returned.
    let harness = TestHarness::new().await;
    let group = Group::default();
    let user_id = UserId::new();

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();

    let result = harness
        .repository
        .remove_member_from_group(group.id(), MemberId::User(user_id))
        .await;

    assert!(matches!(
        result,
        Err(Error::UserNotFound(id)) if id == user_id
    ));
}

#[tokio::test]
async fn should_reject_unknown_group_member() {
    // Remove a nonexistent nested group from an existing group.
    // Verify that GroupNotFound is returned.
    let harness = TestHarness::new().await;
    let parent = Group::default();
    let child_id = GroupId::new();

    harness
        .repository
        .create_group(parent.clone())
        .await
        .unwrap();

    let result = harness
        .repository
        .remove_member_from_group(parent.id(), MemberId::Group(child_id))
        .await;

    assert!(matches!(
        result,
        Err(Error::GroupNotFound(id)) if id == child_id
    ));
}

#[tokio::test]
async fn should_preserve_other_memberships() {
    // Remove one member from a group containing multiple members.
    // Verify that the other memberships remain unchanged.
    let harness = TestHarness::new().await;
    let parent = Group::default();
    let child1 = Group::default();
    let child2 = Group::default();

    for group in [&parent, &child1, &child2] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    harness
        .repository
        .add_member_to_group(parent.id(), MemberId::Group(child1.id()))
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(parent.id(), MemberId::Group(child2.id()))
        .await
        .unwrap();

    harness
        .repository
        .remove_member_from_group(parent.id(), MemberId::Group(child1.id()))
        .await
        .unwrap();

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.members(), &[MemberId::Group(child2.id())]);
}

#[tokio::test]
async fn should_preserve_member_entity() {
    // Remove a user or nested group membership.
    // Verify that the referenced entity still exists.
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

    harness
        .repository
        .remove_member_from_group(parent.id(), MemberId::User(user.id))
        .await
        .unwrap();

    harness
        .repository
        .remove_member_from_group(parent.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    let child_retrieved = harness.repository.get_group(child.id()).await.unwrap();

    let user_exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
            .bind(user.id)
            .fetch_one(&harness.pool)
            .await
            .unwrap();

    assert_eq!(child_retrieved, child);
    assert!(user_exists);
}

#[tokio::test]
async fn should_remove_only_requested_member_type() {
    // Add a user and a nested group to the same parent group.
    // Remove one membership.
    // Verify that the other membership remains unchanged.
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

    harness
        .repository
        .remove_member_from_group(parent.id(), MemberId::User(user.id))
        .await
        .unwrap();

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.members(), &[MemberId::Group(child.id())]);
}
