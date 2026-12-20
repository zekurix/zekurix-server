use axum::http::StatusCode;
use uuid::Uuid;

use crate::server::harness::TestHarness;
use crate::server::problem::{
    assert_group_membership_cycle, assert_group_not_found, assert_http_unauthorized,
};

use super::fixtures::create_group;
use super::models::{GroupResponse, MemberResponse};
use super::requests::{add_group_member, get_group};

#[tokio::test]
async fn should_add_group_member() {
    let harness = TestHarness::new().await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;

    add_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = get_group(&harness, &parent.id, "admin").await;
    response.assert_status_ok();
    let fetched: GroupResponse = response.json();
    assert_eq!(
        fetched.members,
        vec![MemberResponse {
            r#type: "group".to_owned(),
            id: child.id,
        }]
    );
}

#[tokio::test]
async fn should_add_group_member_twice() {
    let harness = TestHarness::new().await;
    let parent = create_group(&harness, "admin").await;
    let child = create_group(&harness, "admin").await;

    add_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
    add_group_member(&harness, &parent.id, &child.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = get_group(&harness, &parent.id, "admin").await;
    response.assert_status_ok();
    let fetched: GroupResponse = response.json();
    assert_eq!(
        fetched.members,
        vec![MemberResponse {
            r#type: "group".to_owned(),
            id: child.id,
        }]
    );
}

#[tokio::test]
async fn should_reject_adding_unknown_group_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let member_id = Uuid::now_v7().to_string();

    let response = add_group_member(&harness, &group.id, &member_id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_reject_adding_member_to_unknown_group() {
    let harness = TestHarness::new().await;
    let group_id = Uuid::now_v7().to_string();
    let member = create_group(&harness, "admin").await;

    let response = add_group_member(&harness, &group_id, &member.id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_reject_group_membership_cycle() {
    let harness = TestHarness::new().await;
    let first = create_group(&harness, "admin").await;
    let second = create_group(&harness, "admin").await;

    add_group_member(&harness, &first.id, &second.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = add_group_member(&harness, &second.id, &first.id, "admin").await;

    assert_group_membership_cycle(&response);
}

#[tokio::test]
async fn should_reject_self_membership() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    let response = add_group_member(&harness, &group.id, &group.id, "admin").await;

    assert_group_membership_cycle(&response);
}

#[tokio::test]
async fn should_require_authentication_to_add_group_member() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let member = create_group(&harness, "admin").await;

    let response = harness
        .server
        .put(&format!("/api/v1/groups/{}/groups/{}", group.id, member.id))
        .await;

    assert_http_unauthorized(&response);
}
