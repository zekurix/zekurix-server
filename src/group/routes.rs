use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post, put},
};

use crate::Application;

use super::handlers;

pub fn router() -> Router<Arc<Application>> {
    Router::new()
        .route("/", post(handlers::create_group).get(handlers::list_groups))
        .route(
            "/{id}",
            get(handlers::get_group).delete(handlers::delete_group),
        )
        .route(
            "/{group_id}/groups/{member_id}",
            put(handlers::add_group_member_to_group)
                .delete(handlers::remove_group_member_from_group),
        )
        .route(
            "/{group_id}/users/{member_id}",
            put(handlers::add_user_member_to_group).delete(handlers::remove_user_member_from_group),
        )
        .route("/{id}/parents", get(handlers::list_group_parents))
}
