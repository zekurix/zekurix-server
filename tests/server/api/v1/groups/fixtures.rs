use axum::http::StatusCode;

use crate::server::harness::TestHarness;

use super::models::GroupResponse;
use super::requests::{
    add_group_member as request_add_group_member, add_user_member as request_add_user_member,
    create_group as request_create_group,
};

pub(crate) async fn create_group(harness: &TestHarness, actor: &str) -> GroupResponse {
    let response = request_create_group(harness, actor).await;

    response.assert_status(StatusCode::CREATED);
    response.json()
}

pub(crate) async fn create_groups(harness: &TestHarness, count: usize) -> Vec<String> {
    let mut ids = Vec::with_capacity(count);

    for _ in 0..count {
        ids.push(create_group(harness, "admin").await.id);
    }

    ids.sort();
    ids
}

pub(crate) async fn add_user_member(harness: &TestHarness, group_id: &str, user_id: &str) {
    request_add_user_member(harness, group_id, user_id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
}

pub(crate) async fn add_group_member(harness: &TestHarness, group_id: &str, member_id: &str) {
    request_add_group_member(harness, group_id, member_id, "admin")
        .await
        .assert_status(StatusCode::NO_CONTENT);
}
