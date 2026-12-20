use crate::server::harness::TestHarness;
use crate::server::problem::{assert_http_unauthorized, assert_query_invalid};

use super::fixtures::create_groups;
use super::models::PaginatedGroupSummariesResponse;
use super::requests::list_groups;

#[tokio::test]
async fn should_list_groups_with_default_pagination() {
    let harness = TestHarness::new().await;
    let expected = create_groups(&harness, 3).await;

    let response = list_groups(&harness, None, "admin").await;

    response.assert_status_ok();
    let body: PaginatedGroupSummariesResponse = response.json();

    assert_eq!(
        body.groups
            .into_iter()
            .map(|group| group.id)
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(body.pagination.limit, 50);
    assert_eq!(body.pagination.offset, 0);
    assert_eq!(body.pagination.total, expected.len() as u64);
}

#[tokio::test]
async fn should_apply_limit_and_offset() {
    let harness = TestHarness::new().await;
    let groups = create_groups(&harness, 5).await;

    let response = list_groups(&harness, Some("limit=2&offset=1"), "admin").await;

    response.assert_status_ok();
    let body: PaginatedGroupSummariesResponse = response.json();

    assert_eq!(
        body.groups
            .into_iter()
            .map(|group| group.id)
            .collect::<Vec<_>>(),
        groups[1..3]
    );
    assert_eq!(body.pagination.limit, 2);
    assert_eq!(body.pagination.offset, 1);
    assert_eq!(body.pagination.total, groups.len() as u64);
}

#[tokio::test]
async fn should_return_empty_page_when_offset_exceeds_group_count() {
    let harness = TestHarness::new().await;
    let groups = create_groups(&harness, 2).await;

    let response = list_groups(&harness, Some("limit=2&offset=100"), "admin").await;

    response.assert_status_ok();
    let body: PaginatedGroupSummariesResponse = response.json();

    assert!(body.groups.is_empty());
    assert_eq!(body.pagination.limit, 2);
    assert_eq!(body.pagination.offset, 100);
    assert_eq!(body.pagination.total, groups.len() as u64);
}

#[tokio::test]
async fn should_reject_invalid_query() {
    let harness = TestHarness::new().await;

    for query in [
        "limit=0",
        "limit=101",
        "limit=-1",
        "limit=invalid",
        "offset=-1",
        "offset=invalid",
    ] {
        let response = list_groups(&harness, Some(query), "admin").await;

        assert_query_invalid(&response);
    }
}

#[tokio::test]
async fn should_require_authentication_to_list_groups() {
    let harness = TestHarness::new().await;

    let response = harness.server.get("/api/v1/groups").await;

    assert_http_unauthorized(&response);
}
