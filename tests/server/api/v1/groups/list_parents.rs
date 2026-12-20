use axum::http::StatusCode;

use crate::server::harness::TestHarness;
use crate::server::problem::{assert_group_not_found, assert_http_unauthorized};

use super::fixtures::create_group;
use super::models::GroupSummariesResponse;
use super::requests::{add_group_member, list_group_parents};

#[tokio::test]
async fn should_list_direct_parents() {
    let harness = TestHarness::new().await;
    let grandparent = create_group(&harness, "admin").await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;

    add_group_member(&harness, &grandparent.id, &parent.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
    add_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = list_group_parents(&harness, &child.id, None, "admin").await;
    response.assert_status_ok();
    let direct: GroupSummariesResponse = response.json();
    assert_eq!(direct.groups.len(), 1);
    assert_eq!(direct.groups[0].id, parent.id);
}

#[tokio::test]
async fn should_list_recursive_parents() {
    let harness = TestHarness::new().await;
    let grandparent = create_group(&harness, "admin").await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;

    add_group_member(&harness, &grandparent.id, &parent.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
    add_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = list_group_parents(&harness, &child.id, Some("recursive=true"), "admin").await;
    response.assert_status_ok();
    let recursive: GroupSummariesResponse = response.json();
    let mut ids = recursive
        .groups
        .into_iter()
        .map(|group| group.id)
        .collect::<Vec<_>>();
    ids.sort();
    let mut expected = vec![grandparent.id, parent.id];
    expected.sort();
    assert_eq!(ids, expected);
}

#[tokio::test]
async fn should_return_empty_direct_parents() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    let response = list_group_parents(&harness, &group.id, None, "admin").await;

    response.assert_status_ok();
    let body: GroupSummariesResponse = response.json();
    assert!(body.groups.is_empty());
}

#[tokio::test]
async fn should_return_empty_recursive_parents() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    let response = list_group_parents(&harness, &group.id, Some("recursive=true"), "admin").await;

    response.assert_status_ok();
    let body: GroupSummariesResponse = response.json();
    assert!(body.groups.is_empty());
}

#[tokio::test]
async fn should_return_not_found_for_unknown_group_parents() {
    let harness = TestHarness::new().await;
    let group_id = uuid::Uuid::now_v7().to_string();

    let response = list_group_parents(&harness, &group_id, None, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_list_group_parents() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    let response = harness
        .server
        .get(&format!("/api/v1/groups/{}/parents", group.id))
        .await;

    assert_http_unauthorized(&response);
}
