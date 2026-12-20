use axum::http::StatusCode;
use uuid::Uuid;

use crate::server::api::v1::users::fixtures::create_user;
use crate::server::harness::TestHarness;
use crate::server::problem::{
    assert_group_not_found, assert_http_unauthorized, assert_user_not_found,
};

use super::fixtures::create_group;
use super::models::{GroupResponse, MemberResponse};
use super::requests::{add_user_member, get_group};

#[tokio::test]
async fn should_add_user_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user = create_user(&harness, "Alice").await;

    add_user_member(&harness, &group.id, &user.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = get_group(&harness, &group.id, "admin").await;
    response.assert_status_ok();
    let fetched: GroupResponse = response.json();
    assert_eq!(
        fetched.members,
        vec![MemberResponse {
            r#type: "user".to_owned(),
            id: user.id,
        }]
    );
}

#[tokio::test]
async fn should_add_user_member_twice() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user = create_user(&harness, "Alice").await;

    add_user_member(&harness, &group.id, &user.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
    add_user_member(&harness, &group.id, &user.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = get_group(&harness, &group.id, "admin").await;
    response.assert_status_ok();
    let fetched: GroupResponse = response.json();
    assert_eq!(
        fetched.members,
        vec![MemberResponse {
            r#type: "user".to_owned(),
            id: user.id,
        }]
    );
}

#[tokio::test]
async fn should_reject_adding_unknown_user_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user_id = Uuid::now_v7().to_string();

    let response = add_user_member(&harness, &group.id, &user_id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_reject_adding_user_member_to_unknown_group() {
    let harness = TestHarness::new().await;
    let group_id = Uuid::now_v7().to_string();
    let user = create_user(&harness, "Alice").await;

    let response = add_user_member(&harness, &group_id, &user.id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_add_user_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let user = create_user(&harness, "Alice").await;

    let response = harness
        .server
        .put(&format!("/api/v1/groups/{}/users/{}", group.id, user.id))
        .await;

    assert_http_unauthorized(&response);
}
