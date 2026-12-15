use zekurix_server::group::{Group, GroupRepository, GroupSummary, MemberId};
use zekurix_server::router::Pagination;

use super::harness::TestHarness;

#[tokio::test]
async fn should_list_empty_groups() {
    // List groups when no groups exist.
    // Verify that the result is empty and the total is zero.
    let harness = TestHarness::new().await;
    let pagination = Pagination::default();

    let page = harness.repository.list_groups(pagination).await.unwrap();

    assert!(page.items.is_empty());
    assert_eq!(page.pagination, pagination);
    assert_eq!(page.total, 0);
}

#[tokio::test]
async fn should_list_groups() {
    // Create multiple groups and list them.
    // Verify that all group IDs are returned.
    let harness = TestHarness::new().await;
    let groups = vec![Group::default(), Group::default(), Group::default()];

    for group in &groups {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    let page = harness
        .repository
        .list_groups(Pagination::default())
        .await
        .unwrap();

    let mut expected: Vec<_> = groups
        .iter()
        .map(|group| GroupSummary::from_parts(group.id()))
        .collect();
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(page.items, expected);
    assert_eq!(page.total, 3);
}

#[tokio::test]
async fn should_return_group_summaries() {
    // List groups containing members.
    // Verify that only group summaries are returned.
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

    let page = harness
        .repository
        .list_groups(Pagination::default())
        .await
        .unwrap();

    let mut expected = vec![
        GroupSummary::from_parts(parent.id()),
        GroupSummary::from_parts(child.id()),
    ];
    expected.sort_by_key(GroupSummary::id);

    assert_eq!(page.items, expected);
    assert_eq!(page.total, 2);
}

#[tokio::test]
async fn should_paginate_groups() {
    // Create more groups than the requested page size.
    // Verify limit, offset, total and returned items.
    let harness = TestHarness::new().await;
    let mut groups = Vec::new();

    for _ in 0..5 {
        let group = Group::default();
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
        groups.push(GroupSummary::from_parts(group.id()));
    }

    groups.sort_by_key(GroupSummary::id);

    let pagination = Pagination {
        limit: 2,
        offset: 1,
    };

    let page = harness.repository.list_groups(pagination).await.unwrap();

    assert_eq!(page.items, groups[1..3]);
    assert_eq!(page.pagination, pagination);
    assert_eq!(page.total, 5);
}

#[tokio::test]
async fn should_return_empty_page_beyond_last_group() {
    // Request a page beyond the available groups.
    // Verify that the page is empty while the total remains correct.
    let harness = TestHarness::new().await;

    for _ in 0..3 {
        harness
            .repository
            .create_group(Group::default())
            .await
            .unwrap();
    }

    let pagination = Pagination {
        limit: 2,
        offset: 10,
    };

    let page = harness.repository.list_groups(pagination).await.unwrap();

    assert!(page.items.is_empty());
    assert_eq!(page.pagination, pagination);
    assert_eq!(page.total, 3);
}

#[tokio::test]
async fn should_list_groups_in_deterministic_order() {
    // Create groups in a different order from their IDs.
    // Verify that pagination returns groups ordered by ID.
    let harness = TestHarness::new().await;
    let mut groups = [Group::default(), Group::default(), Group::default()];

    groups.sort_by_key(Group::id);

    for group in groups.iter().rev() {
        harness
            .repository
            .create_group(group.clone())
            .await
            .unwrap();
    }

    let page = harness
        .repository
        .list_groups(Pagination::default())
        .await
        .unwrap();

    let expected: Vec<_> = groups
        .iter()
        .map(|group| GroupSummary::from_parts(group.id()))
        .collect();

    assert_eq!(page.items, expected);
    assert_eq!(page.total, 3);
}
