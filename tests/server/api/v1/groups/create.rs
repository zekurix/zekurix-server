use axum::http::{StatusCode, header};
use uuid::Uuid;

use crate::server::harness::TestHarness;
use crate::server::problem::assert_http_unauthorized;

use super::models::GroupResponse;
use super::requests::create_group;

#[tokio::test]
async fn should_create_group() {
    let harness = TestHarness::new().await;

    let response = create_group(&harness, "admin").await;

    response.assert_status(StatusCode::CREATED);
    assert_eq!(response.content_type(), "application/json");

    let group: GroupResponse = response.json();
    Uuid::parse_str(&group.id).expect("group ID should be a valid UUID");
    assert!(group.members.is_empty());

    let location = response
        .headers()
        .get(header::LOCATION)
        .expect("Location header should be present")
        .to_str()
        .unwrap();
    assert_eq!(location, format!("/api/v1/groups/{}", group.id));
}

#[tokio::test]
async fn should_require_authentication_to_create_group() {
    let harness = TestHarness::new().await;

    let response = harness.server.post("/api/v1/groups").await;

    assert_http_unauthorized(&response);
}
