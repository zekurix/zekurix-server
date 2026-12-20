use axum::http::header;
use axum_test::TestResponse;

use crate::server::harness::TestHarness;

pub(super) async fn create_group(harness: &TestHarness, actor: &str) -> TestResponse {
    harness
        .server
        .post("/api/v1/groups")
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn get_group(harness: &TestHarness, group_id: &str, actor: &str) -> TestResponse {
    harness
        .server
        .get(&format!("/api/v1/groups/{group_id}"))
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn list_groups(
    harness: &TestHarness,
    query: Option<&str>,
    actor: &str,
) -> TestResponse {
    let uri = match query {
        Some(query) => format!("/api/v1/groups?{query}"),
        None => "/api/v1/groups".to_owned(),
    };

    harness
        .server
        .get(&uri)
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn delete_group(
    harness: &TestHarness,
    group_id: &str,
    actor: &str,
) -> TestResponse {
    harness
        .server
        .delete(&format!("/api/v1/groups/{group_id}"))
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn add_user_member(
    harness: &TestHarness,
    group_id: &str,
    user_id: &str,
    actor: &str,
) -> TestResponse {
    harness
        .server
        .put(&format!("/api/v1/groups/{group_id}/users/{user_id}"))
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn remove_user_member(
    harness: &TestHarness,
    group_id: &str,
    user_id: &str,
    actor: &str,
) -> TestResponse {
    harness
        .server
        .delete(&format!("/api/v1/groups/{group_id}/users/{user_id}"))
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn add_group_member(
    harness: &TestHarness,
    group_id: &str,
    member_id: &str,
    actor: &str,
) -> TestResponse {
    harness
        .server
        .put(&format!("/api/v1/groups/{group_id}/groups/{member_id}"))
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn remove_group_member(
    harness: &TestHarness,
    group_id: &str,
    member_id: &str,
    actor: &str,
) -> TestResponse {
    harness
        .server
        .delete(&format!("/api/v1/groups/{group_id}/groups/{member_id}"))
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}

pub(super) async fn list_group_parents(
    harness: &TestHarness,
    group_id: &str,
    query: Option<&str>,
    actor: &str,
) -> TestResponse {
    let uri = match query {
        Some(query) => format!("/api/v1/groups/{group_id}/parents?{query}"),
        None => format!("/api/v1/groups/{group_id}/parents"),
    };

    harness
        .server
        .get(&uri)
        .add_header(header::AUTHORIZATION, harness.authentication.header(actor))
        .await
}
