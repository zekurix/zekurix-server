use axum::http::StatusCode;
use uuid::Uuid;

use crate::server::harness::TestHarness;
use crate::server::problem::{assert_group_not_found, assert_http_unauthorized};

use super::fixtures::{add_group_member, create_group};
use super::models::GroupResponse;
use super::requests::{get_group, remove_group_member};

#[tokio::test]
async fn should_remove_group_member() {
    let harness = TestHarness::new().await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;
    add_group_member(&harness, &parent.id, &child.id).await;

    remove_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = get_group(&harness, &parent.id, "admin").await;
    response.assert_status_ok();
    let fetched: GroupResponse = response.json();
    assert!(fetched.members.is_empty());
}

#[tokio::test]
async fn should_remove_group_member_twice() {
    let harness = TestHarness::new().await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;
    add_group_member(&harness, &parent.id, &child.id).await;

    remove_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
    remove_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn should_reject_removing_unknown_group_member() {
    let harness = TestHarness::new().await;
    let parent = create_group(&harness, "admin").await;
    let member_id = Uuid::now_v7().to_string();

    let response = remove_group_member(&harness, &parent.id, &member_id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_reject_removing_member_from_unknown_group() {
    let harness = TestHarness::new().await;
    let group_id = Uuid::now_v7().to_string();
    let member = create_group(&harness, "admin").await;

    let response = remove_group_member(&harness, &group_id, &member.id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_remove_group_member() {
    let harness = TestHarness::new().await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;
    add_group_member(&harness, &parent.id, &child.id).await;

    let response = harness
        .server
        .delete(&format!("/api/v1/groups/{}/groups/{}", parent.id, child.id))
        .await;

    assert_http_unauthorized(&response);
}
