use uuid::Uuid;

use crate::server::api::v1::users::fixtures::create_user;
use crate::server::harness::TestHarness;
use crate::server::problem::{assert_group_not_found, assert_http_unauthorized};

use super::fixtures::{add_group_member, add_user_member, create_group};
use super::models::{GroupResponse, MemberResponse};
use super::requests::get_group;

#[tokio::test]
async fn should_get_group() {
    let harness = TestHarness::new().await;
    let created = create_group(&harness, "admin").await;

    let response = get_group(&harness, &created.id, "admin").await;

    response.assert_status_ok();
    assert_eq!(response.content_type(), "application/json");

    let fetched: GroupResponse = response.json();
    assert_eq!(fetched, created);
}

#[tokio::test]
async fn should_get_group_with_user_and_group_members() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;
    let member_group = create_group(&harness, "admin").await;
    let user = create_user(&harness, "Alice").await;

    add_group_member(&harness, &group.id, &member_group.id).await;
    add_user_member(&harness, &group.id, &user.id).await;

    let response = get_group(&harness, &group.id, "admin").await;

    response.assert_status_ok();
    let fetched: GroupResponse = response.json();
    assert_eq!(fetched.id, group.id);
    assert_eq!(
        fetched.members,
        vec![
            MemberResponse {
                r#type: "user".to_owned(),
                id: user.id,
            },
            MemberResponse {
                r#type: "group".to_owned(),
                id: member_group.id,
            },
        ]
    );
}

#[tokio::test]
async fn should_return_not_found_for_unknown_group() {
    let harness = TestHarness::new().await;
    let group_id = Uuid::now_v7().to_string();

    let response = get_group(&harness, &group_id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_get_group() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    let response = harness
        .server
        .get(&format!("/api/v1/groups/{}", group.id))
        .await;

    assert_http_unauthorized(&response);
}
