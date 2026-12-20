use crate::server::api::v1::groups::fixtures::{add_group_member, add_user_member, create_group};
use crate::server::api::v1::groups::models::GroupSummariesResponse;
use crate::server::harness::TestHarness;
use crate::server::problem::{assert_http_unauthorized, assert_user_not_found};

use super::fixtures::create_user;
use super::requests::list_user_groups;

#[tokio::test]
async fn should_list_groups_for_user() {
    let harness = TestHarness::new().await;
    let user = create_user(&harness, "Alice").await;

    let group = create_group(&harness, "admin").await;
    add_user_member(&harness, &group.id, &user.id).await;

    let response = list_user_groups(&harness, &user.id, None, "admin").await;
    response.assert_status_ok();
    let body: GroupSummariesResponse = response.json();
    assert_eq!(body.groups.len(), 1);
    assert_eq!(body.groups[0].id, group.id);
}

#[tokio::test]
async fn should_list_groups_for_user_recursively() {
    let harness = TestHarness::new().await;
    let user = create_user(&harness, "Alice").await;

    let grandparent = create_group(&harness, "admin").await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;

    add_group_member(&harness, &grandparent.id, &parent.id).await;
    add_group_member(&harness, &parent.id, &child.id).await;
    add_user_member(&harness, &child.id, &user.id).await;

    let response = list_user_groups(&harness, &user.id, Some("recursive=true"), "admin").await;
    response.assert_status_ok();
    let body: GroupSummariesResponse = response.json();
    let mut actual = body
        .groups
        .into_iter()
        .map(|group| group.id)
        .collect::<Vec<_>>();
    actual.sort();

    let mut expected = vec![grandparent.id, parent.id, child.id];
    expected.sort();

    assert_eq!(actual, expected);
}

#[tokio::test]
async fn should_list_groups_for_user_non_recursively() {
    let harness = TestHarness::new().await;
    let user = create_user(&harness, "Alice").await;

    let grandparent = create_group(&harness, "admin").await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;

    add_group_member(&harness, &grandparent.id, &parent.id).await;
    add_group_member(&harness, &parent.id, &child.id).await;
    add_user_member(&harness, &child.id, &user.id).await;

    let response = list_user_groups(&harness, &user.id, Some("recursive=false"), "admin").await;
    response.assert_status_ok();
    let body: GroupSummariesResponse = response.json();

    assert_eq!(body.groups.len(), 1);
    assert_eq!(body.groups[0].id, child.id);
}

#[tokio::test]
async fn should_return_not_found_for_unknown_user_groups() {
    let harness = TestHarness::new().await;
    let user_id = uuid::Uuid::now_v7().to_string();

    let response = list_user_groups(&harness, &user_id, None, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_list_user_groups() {
    let harness = TestHarness::new().await;
    let actor = "Alice";
    let user = create_user(&harness, actor).await;

    let response = harness
        .server
        .get(&format!("/api/v1/users/{}/groups", user.id))
        .await;

    assert_http_unauthorized(&response);
}
