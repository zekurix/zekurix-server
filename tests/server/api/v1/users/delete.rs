use axum::http::StatusCode;
use uuid::Uuid;

use crate::server::harness::TestHarness;
use crate::server::problem::{
    assert_cannot_remove_last_super_admin, assert_http_forbidden, assert_http_unauthorized,
    assert_user_not_found,
};

use super::fixtures::{
    create_user, create_user_with_all_permissions_except, create_user_with_only_permission,
    create_user_without_permissions,
};
use super::models::UserResponse;
use super::requests::{delete_user, get_current_user, get_user};

#[tokio::test]
async fn should_delete_user_as_admin() {
    let harness = TestHarness::new().await;
    let alice = create_user(&harness, "Alice").await;

    let response = delete_user(&harness, &alice.id, "admin").await;

    response.assert_status(StatusCode::NO_CONTENT);

    let response = get_user(&harness, &alice.id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_delete_current_user() {
    let harness = TestHarness::new().await;
    let alice = create_user(&harness, "Alice").await;

    let response = delete_user(&harness, &alice.id, "Alice").await;

    response.assert_status(StatusCode::NO_CONTENT);

    let response = get_user(&harness, &alice.id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_reject_deleting_last_super_admin() {
    // Attempt to delete the last super-admin and verify that
    // the API returns a conflict.
    let harness = TestHarness::new().await;

    let response = get_current_user(&harness, "admin").await;
    response.assert_status_ok();
    let admin = response.json::<UserResponse>();

    let response = delete_user(&harness, &admin.id, "admin").await;

    assert_cannot_remove_last_super_admin(&response);
}

#[tokio::test]
async fn should_recreate_user_after_login_following_deletion() {
    let harness = TestHarness::new().await;
    let alice = create_user(&harness, "Alice").await;

    let response = delete_user(&harness, &alice.id, "admin").await;

    response.assert_status(StatusCode::NO_CONTENT);

    let response = get_current_user(&harness, "Alice").await;

    response.assert_status_ok();

    let recreated: UserResponse = response.json();

    assert_ne!(recreated.id, alice.id);

    let response = get_user(&harness, &recreated.id, "admin").await;

    response.assert_status_ok();
}

#[tokio::test]
async fn should_return_not_found_when_deleting_unknown_user() {
    let harness = TestHarness::new().await;
    let user_id = Uuid::now_v7().to_string();

    let response = delete_user(&harness, &user_id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_return_not_found_when_deleting_user_twice() {
    let harness = TestHarness::new().await;
    let alice = create_user(&harness, "Alice").await;

    let response = delete_user(&harness, &alice.id, "admin").await;

    response.assert_status(StatusCode::NO_CONTENT);

    let response = delete_user(&harness, &alice.id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_require_authentication_to_delete_user() {
    let harness = TestHarness::new().await;
    let alice = create_user(&harness, "Alice").await;

    let response = harness
        .server
        .delete(&format!("/api/v1/users/{}", alice.id))
        .await;

    assert_http_unauthorized(&response);
}

#[tokio::test]
async fn should_allow_user_without_permissions_to_delete_themselves() {
    let harness = TestHarness::new().await;
    let actor = create_user_without_permissions(&harness).await;

    let response = get_current_user(&harness, &actor).await;
    response.assert_status_ok();
    let user: UserResponse = response.json();

    let response = delete_user(&harness, &user.id, &actor).await;

    response.assert_status(StatusCode::NO_CONTENT);

    let response = get_user(&harness, &user.id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_delete_user_for_user_with_only_users_delete_permission() {
    let harness = TestHarness::new().await;
    let target = create_user(&harness, "Alice").await;
    let actor = create_user_with_only_permission(&harness, "users:delete").await;

    let response = delete_user(&harness, &target.id, &actor).await;

    response.assert_status(StatusCode::NO_CONTENT);

    let response = get_user(&harness, &target.id, "admin").await;

    assert_user_not_found(&response);
}

#[tokio::test]
async fn should_reject_user_deletion_without_permissions() {
    let harness = TestHarness::new().await;
    let target = create_user(&harness, "Alice").await;
    let actor = create_user_without_permissions(&harness).await;

    let response = delete_user(&harness, &target.id, &actor).await;

    assert_http_forbidden(&response);
}

#[tokio::test]
async fn should_reject_user_deletion_without_users_delete_permission() {
    let harness = TestHarness::new().await;
    let target = create_user(&harness, "Alice").await;
    let actor = create_user_with_all_permissions_except(&harness, "users:delete").await;

    let response = delete_user(&harness, &target.id, &actor).await;

    assert_http_forbidden(&response);
}
