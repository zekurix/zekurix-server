use zekurix_server::error::Error;
use zekurix_server::group::{Group, GroupId, GroupRepository, MemberId};
use zekurix_server::user::UserRepository;

use crate::repositories::postgres::fixtures::user_with_identity;

use super::harness::TestHarness;

#[tokio::test]
async fn should_get_empty_group() {
    // Retrieve an existing group without members.
    // Verify that its ID is correct and its members are empty.
    let harness = TestHarness::new().await;
    let group = Group::default();

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();

    let retrieved = harness.repository.get_group(group.id()).await.unwrap();

    assert_eq!(retrieved, group);
}

#[tokio::test]
async fn should_get_group_with_user_members() {
    // Retrieve a group containing multiple users.
    // Verify that all user members are returned.
    let harness = TestHarness::new().await;
    let group = Group::default();

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();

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
        .add_member_to_group(group.id(), MemberId::User(user1.id))
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(group.id(), MemberId::User(user2.id))
        .await
        .unwrap();

    let retrieved = harness.repository.get_group(group.id()).await.unwrap();

    assert_eq!(retrieved.id(), group.id());
    assert_eq!(retrieved.members().len(), 2);
    assert!(retrieved.members().contains(&MemberId::User(user1.id)));
    assert!(retrieved.members().contains(&MemberId::User(user2.id)));
}

#[tokio::test]
async fn should_get_group_with_group_members() {
    // Retrieve a group containing nested groups.
    // Verify that all direct group members are returned.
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

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.id(), parent.id());
    assert_eq!(retrieved.members().len(), 2);
    assert!(retrieved.members().contains(&MemberId::Group(child1.id())));
    assert!(retrieved.members().contains(&MemberId::Group(child2.id())));
}

#[tokio::test]
async fn should_get_group_with_mixed_members() {
    // Retrieve a group containing both users and nested groups.
    // Verify that all members are returned with their correct types.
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

    let (user, identity) = user_with_identity("test-issuer", "test-subject");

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

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.id(), parent.id());
    assert_eq!(retrieved.members().len(), 2);
    assert!(retrieved.members().contains(&MemberId::User(user.id)));
    assert!(retrieved.members().contains(&MemberId::Group(child.id())));
}

#[tokio::test]
async fn should_not_expand_nested_groups() {
    // Retrieve a group containing a nested group with its own members.
    // Verify that only direct members are returned.
    let harness = TestHarness::new().await;
    let parent = Group::default();
    let child = Group::default();
    let grandchild = Group::default();

    for group in [&parent, &child, &grandchild] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    harness
        .repository
        .add_member_to_group(parent.id(), MemberId::Group(child.id()))
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(child.id(), MemberId::Group(grandchild.id()))
        .await
        .unwrap();

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.id(), parent.id());
    assert_eq!(retrieved.members(), &[MemberId::Group(child.id())]);
}

#[tokio::test]
async fn should_reject_unknown_group() {
    // Retrieve a nonexistent group.
    // Verify that GroupNotFound is returned.
    let harness = TestHarness::new().await;
    let id = GroupId::new();

    let result = harness.repository.get_group(id).await;

    assert!(matches!(
        result,
        Err(Error::GroupNotFound(missing)) if missing == id
    ));
}
