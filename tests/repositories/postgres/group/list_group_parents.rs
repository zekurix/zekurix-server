use zekurix_server::error::Error;
use zekurix_server::group::{Group, GroupId, GroupRepository, GroupSummary, MemberId};

use super::harness::TestHarness;

#[tokio::test]
async fn should_return_empty_list_for_group_without_parents() {
    // List parents of an existing group without parent memberships.
    // Verify that an empty list is returned.
    let harness = TestHarness::new().await;
    let group = Group::default();

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();

    for recursive in [false, true] {
        let parents = harness
            .repository
            .list_group_parents(group.id(), recursive)
            .await
            .unwrap();

        assert!(parents.is_empty());
    }
}

#[tokio::test]
async fn should_list_direct_parent_groups() {
    // Add a group to multiple parent groups.
    // Verify that all direct parents are returned.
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

    for parent in [&parent1, &parent2] {
        harness
            .repository
            .add_member_to_group(parent.id(), MemberId::Group(child.id()))
            .await
            .unwrap();
    }

    let parents = harness
        .repository
        .list_group_parents(child.id(), false)
        .await
        .unwrap();

    let mut expected = vec![
        GroupSummary::from_parts(parent1.id()),
        GroupSummary::from_parts(parent2.id()),
    ];
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(parents, expected);
}

#[tokio::test]
async fn should_not_include_indirect_parents_when_recursive_is_false() {
    // Create A -> B -> C.
    // List parents of C with recursive=false.
    // Verify that only B is returned.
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

    for (parent, child) in [(a.id(), b.id()), (b.id(), c.id())] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    let parents = harness
        .repository
        .list_group_parents(c.id(), false)
        .await
        .unwrap();

    assert_eq!(parents, vec![GroupSummary::from_parts(b.id())]);
}

#[tokio::test]
async fn should_include_indirect_parents_when_recursive_is_true() {
    // Create A -> B -> C.
    // List parents of C with recursive=true.
    // Verify that both A and B are returned.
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

    for (parent, child) in [(a.id(), b.id()), (b.id(), c.id())] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    let parents = harness
        .repository
        .list_group_parents(c.id(), true)
        .await
        .unwrap();

    let mut expected = vec![
        GroupSummary::from_parts(a.id()),
        GroupSummary::from_parts(b.id()),
    ];
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(parents, expected);
}

#[tokio::test]
async fn should_deduplicate_recursive_parents() {
    // Create A -> B -> D and A -> C -> D.
    // Verify that shared ancestors appear only once.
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
        (a.id(), c.id()),
        (b.id(), d.id()),
        (c.id(), d.id()),
    ] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    let parents = harness
        .repository
        .list_group_parents(d.id(), true)
        .await
        .unwrap();

    let mut expected = vec![
        GroupSummary::from_parts(a.id()),
        GroupSummary::from_parts(b.id()),
        GroupSummary::from_parts(c.id()),
    ];
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(parents, expected);
}

#[tokio::test]
async fn should_not_include_group_itself() {
    // Create A -> B -> C.
    // List parents of C recursively.
    // Verify that C is never included in the result.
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

    for (parent, child) in [(a.id(), b.id()), (b.id(), c.id())] {
        harness
            .repository
            .add_member_to_group(parent, MemberId::Group(child))
            .await
            .unwrap();
    }

    let parents = harness
        .repository
        .list_group_parents(c.id(), true)
        .await
        .unwrap();

    assert!(!parents.iter().any(|parent| parent.id() == c.id()));
}

#[tokio::test]
async fn should_reject_unknown_group() {
    // List parents of a nonexistent group.
    // Verify that GroupNotFound is returned.
    let harness = TestHarness::new().await;
    let id = GroupId::new();

    for recursive in [false, true] {
        let result = harness.repository.list_group_parents(id, recursive).await;

        assert!(matches!(
            result,
            Err(Error::GroupNotFound(missing)) if missing == id
        ));
    }
}
