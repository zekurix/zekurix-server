use axum::http::StatusCode;
use uuid::Uuid;

use crate::server::api::v1::users::fixtures::create_user;
use crate::server::harness::TestHarness;
use crate::server::problem::{
    assert_group_not_found, assert_http_unauthorized, assert_user_not_found,
};

use super::fixtures::{add_user_member, create_group};
use super::models::GroupResponse;
use super::requests::{get_group, remove_user_member};

#[tokio::test]
async fn should_remove_user_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user = create_user(&harness, "Alice").await;
    add_user_member(&harness, &group.id, &user.id).await;

    remove_user_member(&harness, &group.id, &user.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = get_group(&harness, &group.id, "admin").await;
    response.assert_status_ok();
    let fetched: GroupResponse = response.json();
    assert!(fetched.members.is_empty());
}

#[tokio::test]
async fn should_remove_user_member_twice() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user = create_user(&harness, "Alice").await;
    add_user_member(&harness, &group.id, &user.id).await;

    remove_user_member(&harness, &group.id, &user.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
    remove_user_member(&harness, &group.id, &user.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn should_reject_removing_unknown_user_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user_id = Uuid::now_v7().to_string();

    let response = remove_user_member(&harness, &group.id, &user_id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_reject_removing_user_member_from_unknown_group() {
    let harness = TestHarness::new().await;
    let group_id = Uuid::now_v7().to_string();
    let user = create_user(&harness, "Alice").await;

    let response = remove_user_member(&harness, &group_id, &user.id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_remove_user_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user = create_user(&harness, "Alice").await;
    add_user_member(&harness, &group.id, &user.id).await;

    let response = harness
        .server
        .delete(&format!("/api/v1/groups/{}/users/{}", group.id, user.id))
        .await;

    assert_http_unauthorized(&response);
}
