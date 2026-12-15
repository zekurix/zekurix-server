use zekurix_server::error::Error;
use zekurix_server::group::{Group, GroupId, GroupRepository, MemberId};
use zekurix_server::user::{UserId, UserRepository};

use crate::repositories::postgres::fixtures::user_with_identity;

use super::harness::TestHarness;

#[tokio::test]
async fn should_add_user_member() {
    // Add an existing user to a group.
    // Verify that the membership is persisted.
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

    let retrieved = harness.repository.get_group(group.id()).await.unwrap();

    assert_eq!(retrieved.members(), &[MemberId::User(user.id)]);
}

#[tokio::test]
async fn should_add_group_member() {
    // Add an existing group as a member of another group.
    // Verify that the membership is persisted.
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

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.members(), &[MemberId::Group(child.id())]);
}

#[tokio::test]
async fn should_allow_mixed_members() {
    // Add users and nested groups to the same group.
    // Verify that all memberships are persisted.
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

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.members().len(), 2);
    assert!(retrieved.members().contains(&MemberId::User(user.id)));
    assert!(retrieved.members().contains(&MemberId::Group(child.id())));
}

#[tokio::test]
async fn should_allow_same_member_in_different_groups() {
    // Add the same user or nested group to multiple parent groups.
    // Verify that all memberships are accepted.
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

    let (user, identity) = user_with_identity("test-issuer", "test-subject");
    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    for parent in [&parent1, &parent2] {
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

        assert_eq!(retrieved.members().len(), 2);
        assert!(retrieved.members().contains(&MemberId::User(user.id)));
        assert!(retrieved.members().contains(&MemberId::Group(child.id())));
    }
}

#[tokio::test]
async fn should_be_idempotent() {
    // Add the same member twice to the same group.
    // Verify that both operations succeed and only one association exists.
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

    for _ in 0..2 {
        harness
            .repository
            .add_member_to_group(parent.id(), MemberId::Group(child.id()))
            .await
            .unwrap();
    }

    let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

    assert_eq!(retrieved.members(), &[MemberId::Group(child.id())]);
}

#[tokio::test]
async fn should_reject_unknown_parent_group() {
    // Add a member to a nonexistent parent group.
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
        .add_member_to_group(parent_id, MemberId::Group(child.id()))
        .await;

    assert!(matches!(
        result,
        Err(Error::GroupNotFound(id)) if id == parent_id
    ));
}

#[tokio::test]
async fn should_reject_unknown_user_member() {
    // Add a nonexistent user to an existing group.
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
        .add_member_to_group(group.id(), MemberId::User(user_id))
        .await;

    assert!(matches!(
        result,
        Err(Error::UserNotFound(id)) if id == user_id
    ));
}

#[tokio::test]
async fn should_reject_unknown_group_member() {
    // Add a nonexistent nested group to an existing group.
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
        .add_member_to_group(parent.id(), MemberId::Group(child_id))
        .await;

    assert!(matches!(
        result,
        Err(Error::GroupNotFound(id)) if id == child_id
    ));
}

#[tokio::test]
async fn should_reject_self_membership() {
    // Attempt to add a group as its own member.
    // Verify that GroupMembershipCycle is returned.
    let harness = TestHarness::new().await;
    let group = Group::default();

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();

    let result = harness
        .repository
        .add_member_to_group(group.id(), MemberId::Group(group.id()))
        .await;

    assert!(matches!(result, Err(Error::GroupMembershipCycle)));

    let retrieved = harness.repository.get_group(group.id()).await.unwrap();
    assert!(retrieved.members().is_empty());
}

#[tokio::test]
async fn should_reject_indirect_membership_cycle() {
    // Attempt to introduce a membership cycle.
    // Verify that existing valid memberships remain unchanged.
    let harness = TestHarness::new().await;
    let a = Group::default();
    let b = Group::default();
    let c = Group::default();

    for group in [&a, &b, &c] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    harness
        .repository
        .add_member_to_group(a.id(), MemberId::Group(b.id()))
        .await
        .unwrap();

    harness
        .repository
        .add_member_to_group(b.id(), MemberId::Group(c.id()))
        .await
        .unwrap();

    let result = harness
        .repository
        .add_member_to_group(c.id(), MemberId::Group(a.id()))
        .await;

    assert!(matches!(result, Err(Error::GroupMembershipCycle)));

    let retrieved_a = harness.repository.get_group(a.id()).await.unwrap();
    let retrieved_b = harness.repository.get_group(b.id()).await.unwrap();
    let retrieved_c = harness.repository.get_group(c.id()).await.unwrap();

    assert_eq!(retrieved_a.members(), &[MemberId::Group(b.id())]);
    assert_eq!(retrieved_b.members(), &[MemberId::Group(c.id())]);
    assert!(retrieved_c.members().is_empty());
}

#[tokio::test]
async fn should_prevent_cycles_under_concurrent_additions() {
    // Concurrently add A -> B and B -> A.
    // Verify that exactly one succeeds and no cycle is persisted.
    for _ in 0..20 {
        let harness = TestHarness::new().await;
        let a = Group::default();
        let b = Group::default();

        harness.repository.create_group(a.clone()).await.unwrap();
        harness.repository.create_group(b.clone()).await.unwrap();

        let first = harness
            .repository
            .add_member_to_group(a.id(), MemberId::Group(b.id()));

        let second = harness
            .repository
            .add_member_to_group(b.id(), MemberId::Group(a.id()));

        let (first_result, second_result) = tokio::join!(first, second);

        assert!(matches!(
            (&first_result, &second_result),
            (Ok(()), Err(Error::GroupMembershipCycle)) | (Err(Error::GroupMembershipCycle), Ok(()))
        ));

        let retrieved_a = harness.repository.get_group(a.id()).await.unwrap();
        let retrieved_b = harness.repository.get_group(b.id()).await.unwrap();

        let total_memberships = retrieved_a.members().len() + retrieved_b.members().len();

        assert_eq!(total_memberships, 1);
    }
}

#[tokio::test]
async fn should_preserve_uniqueness_under_concurrent_additions() {
    // Concurrently add the same member to the same group.
    // Verify that both operations succeed and only one association exists.
    for _ in 0..20 {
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

        let first = harness
            .repository
            .add_member_to_group(parent.id(), MemberId::Group(child.id()));

        let second = harness
            .repository
            .add_member_to_group(parent.id(), MemberId::Group(child.id()));

        let (first_result, second_result) = tokio::join!(first, second);

        assert!(first_result.is_ok());
        assert!(second_result.is_ok());

        let retrieved = harness.repository.get_group(parent.id()).await.unwrap();

        assert_eq!(retrieved.members(), &[MemberId::Group(child.id())]);
    }
}

#[tokio::test]
async fn should_allow_multiple_membership_paths() {
    // Create A -> B -> D and A -> C.
    // Add C -> D and verify that the diamond hierarchy is accepted.
    let harness = TestHarness::new().await;
    let a = Group::default();
    let b = Group::default();
    let c = Group::default();
    let d = Group::default();

    for group in [&a, &b, &c, &d] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    for (parent, child) in [
        (a.id(), b.id()),
        (b.id(), d.id()),
        (a.id(), c.id()),
        (c.id(), d.id()),
    ] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    let retrieved_b = harness.repository.get_group(b.id()).await.unwrap();
    let retrieved_c = harness.repository.get_group(c.id()).await.unwrap();

    assert_eq!(retrieved_b.members(), &[MemberId::Group(d.id())]);
    assert_eq!(retrieved_c.members(), &[MemberId::Group(d.id())]);
}

#[tokio::test]
async fn should_reject_long_indirect_membership_cycle() {
    // Create A -> B -> C -> D -> E.
    // Attempt to add E -> A.
    // Verify that GroupMembershipCycle is returned.
    let harness = TestHarness::new().await;
    let groups: Vec<_> = (0..5).map(|_| Group::default()).collect();

    for group in &groups {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    for pair in groups.windows(2) {
        harness
            .repository
            .add_member_to_group(pair[0].id(), MemberId::Group(pair[1].id()))
            .await
            .unwrap();
    }

    let result = harness
        .repository
        .add_member_to_group(groups[4].id(), MemberId::Group(groups[0].id()))
        .await;

    assert!(matches!(result, Err(Error::GroupMembershipCycle)));

    let retrieved = harness.repository.get_group(groups[4].id()).await.unwrap();
    assert!(retrieved.members().is_empty());
}
