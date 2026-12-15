use zekurix_server::error::Error;
use zekurix_server::group::{Group, GroupRepository, GroupSummary, MemberId};
use zekurix_server::user::{UserId, UserRepository};

use crate::repositories::postgres::fixtures::user_with_identity;

use super::harness::TestHarness;

#[tokio::test]
async fn should_return_empty_list_for_user_without_groups() {
    // List groups of an existing user without memberships.
    // Verify that an empty list is returned.
    let harness = TestHarness::new().await;
    let (user, identity) = user_with_identity("test-issuer", "test-subject");

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    for recursive in [false, true] {
        let groups = harness
            .repository
            .list_user_groups(user.id, recursive)
            .await
            .unwrap();

        assert!(groups.is_empty());
    }
}

#[tokio::test]
async fn should_list_direct_user_groups() {
    // Add a user to multiple groups.
    // Verify that all direct groups are returned.
    let harness = TestHarness::new().await;
    let (user, identity) = user_with_identity("test-issuer", "test-subject");
    let group1 = Group::default();
    let group2 = Group::default();

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    for group in [&group1, &group2] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();

        harness
            .repository
            .add_member_to_group(group.id(), MemberId::User(user.id))
            .await
            .unwrap();
    }

    let groups = harness
        .repository
        .list_user_groups(user.id, false)
        .await
        .unwrap();

    let mut expected = vec![
        GroupSummary::from_parts(group1.id()),
        GroupSummary::from_parts(group2.id()),
    ];
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(groups, expected);
}

#[tokio::test]
async fn should_not_include_indirect_groups_when_recursive_is_false() {
    // Add a user to C in the hierarchy A -> B -> C.
    // List groups with recursive=false.
    // Verify that only C is returned.
    let harness = TestHarness::new().await;
    let (user, identity) = user_with_identity("test-issuer", "test-subject");
    let a = Group::default();
    let b = Group::default();
    let c = Group::default();

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    for group in [&a, &b, &c] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    for (parent, child) in [(a.id(), b.id()), (b.id(), c.id())] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    harness
        .repository
        .add_member_to_group(c.id(), MemberId::User(user.id))
        .await
        .unwrap();

    let groups = harness
        .repository
        .list_user_groups(user.id, false)
        .await
        .unwrap();

    assert_eq!(groups, vec![GroupSummary::from_parts(c.id())]);
}

#[tokio::test]
async fn should_include_indirect_groups_when_recursive_is_true() {
    // Add a user to C in the hierarchy A -> B -> C.
    // List groups with recursive=true.
    // Verify that A, B and C are returned.
    let harness = TestHarness::new().await;
    let (user, identity) = user_with_identity("test-issuer", "test-subject");
    let a = Group::default();
    let b = Group::default();
    let c = Group::default();

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    for group in [&a, &b, &c] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    for (parent, child) in [(a.id(), b.id()), (b.id(), c.id())] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    harness
        .repository
        .add_member_to_group(c.id(), MemberId::User(user.id))
        .await
        .unwrap();

    let groups = harness
        .repository
        .list_user_groups(user.id, true)
        .await
        .unwrap();

    let mut expected = vec![
        GroupSummary::from_parts(a.id()),
        GroupSummary::from_parts(b.id()),
        GroupSummary::from_parts(c.id()),
    ];
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(groups, expected);
}

#[tokio::test]
async fn should_deduplicate_recursive_groups() {
    // Add a user directly to B and C, both nested in A.
    // Verify that the shared ancestor A appears only once.
    let harness = TestHarness::new().await;
    let (user, identity) = user_with_identity("test-issuer", "test-subject");
    let a = Group::default();
    let b = Group::default();
    let c = Group::default();

    harness
        .user_repository
        .create(user.clone(), identity)
        .await
        .unwrap();

    for group in [&a, &b, &c] {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    for (parent, child) in [(a.id(), b.id()), (a.id(), c.id())] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    for group in [&b, &c] {
        harness
            .repository
            .add_member_to_group(group.id(), MemberId::User(user.id))
            .await
            .unwrap();
    }

    let groups = harness
        .repository
        .list_user_groups(user.id, true)
        .await
        .unwrap();

    let mut expected = vec![
        GroupSummary::from_parts(a.id()),
        GroupSummary::from_parts(b.id()),
        GroupSummary::from_parts(c.id()),
    ];
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(groups, expected);
}

#[tokio::test]
async fn should_reject_unknown_user() {
    // List groups of a nonexistent user.
    // Verify that UserNotFound is returned.
    let harness = TestHarness::new().await;
    let id = UserId::new();

    for recursive in [false, true] {
        let result = harness.repository.list_user_groups(id, recursive).await;

        assert!(matches!(
            result,
            Err(Error::UserNotFound(missing)) if missing == id
        ));
    }
}
