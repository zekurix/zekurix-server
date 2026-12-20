use axum::http::StatusCode;
use uuid::Uuid;

use crate::server::harness::TestHarness;
use crate::server::problem::{assert_group_not_found, assert_http_unauthorized};

use super::fixtures::create_group;
use super::requests::{delete_group, get_group};

#[tokio::test]
async fn should_delete_group() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    let response = delete_group(&harness, &group.id, "admin").await;

    response.assert_status(StatusCode::NO_CONTENT);

    let response = get_group(&harness, &group.id, "admin").await;
    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_return_not_found_when_deleting_group_twice() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    delete_group(&harness, &group.id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    let response = delete_group(&harness, &group.id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_return_not_found_when_deleting_unknown_group() {
    let harness = TestHarness::new().await;
    let group_id = Uuid::now_v7().to_string();

    let response = delete_group(&harness, &group_id, "admin").await;

    assert_group_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_delete_group() {
    let harness = TestHarness::new().await;
    let group = create_group(&harness, "admin").await;

    let response = harness
        .server
        .delete(&format!("/api/v1/groups/{}", group.id))
        .await;

    assert_http_unauthorized(&response);
}
