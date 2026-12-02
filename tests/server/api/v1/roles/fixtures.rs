use axum::http::StatusCode;
use serde_json::json;

use crate::server::harness::TestHarness;

use super::models::{RoleResponse, RolesResponse};
use super::requests::{create_role as request_create_role, list_roles};

pub(crate) async fn create_role(
    harness: &TestHarness,
    name: &str,
    permissions: &[&str],
) -> RoleResponse {
    let body = json!({
        "name": name,
        "permissions": permissions,
    });

    let response = request_create_role(harness, body, "admin").await;

    response.assert_status(StatusCode::CREATED);
    response.json()
}

pub(crate) async fn get_role_by_name(harness: &TestHarness, name: &str) -> RoleResponse {
    let query = format!("name={name}");
    let response = list_roles(harness, Some(&query), "admin").await;
    response.assert_status_ok();

    let roles: RolesResponse = response.json();
    roles
        .roles
        .into_iter()
        .find(|role| role.name == name)
        .expect("Role should exist")
}
