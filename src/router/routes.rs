use std::sync::Arc;

use axum::{
    BoxError, Router,
    error_handling::HandleErrorLayer,
    http::{Method, Request, Uri},
    middleware,
};
use tower::{ServiceBuilder, timeout::error::Elapsed};
use tower_http::{
    ServiceBuilderExt,
    request_id::{MakeRequestUuid, RequestId},
    trace::TraceLayer,
};
use tracing::{info_span, warn};

use crate::authorization;
use crate::error::Error;
use crate::group;
use crate::health;
use crate::identity::authenticate;
use crate::openapi;
use crate::user;

use crate::Application;

async fn handle_timeout_error(error: BoxError) -> Error {
    if error.is::<Elapsed>() {
        Error::HttpGatewayTimeout
    } else {
        tracing::error!(%error, "unexpected timeout middleware error");
        Error::InternalError(anyhow::anyhow!("unexpected timeout middleware error"))
    }
}

async fn http_not_found(uri: Uri) -> Error {
    Error::HttpNotFound(uri)
}

async fn http_method_not_allowed(uri: Uri, method: Method) -> Error {
    Error::HttpMethodNotAllowed { uri, method }
}

fn api_v1_router(application: Arc<Application>) -> Router<Arc<Application>> {
    Router::new()
        .nest("/permissions", authorization::permissions_router())
        .nest("/roles", authorization::roles_router())
        .nest("/users", user::router())
        .nest("/groups", group::router())
        .route_layer(middleware::from_fn_with_state(application, authenticate))
}

pub fn router(application: Arc<Application>) -> Router {
    Router::new()
        .merge(openapi::router())
        .nest("/health", health::router())
        .nest("/api/v1", api_v1_router(application.clone()))
        .layer(
            ServiceBuilder::new()
                .set_x_request_id(MakeRequestUuid)
                .layer(
                    TraceLayer::new_for_http().make_span_with(|request: &Request<_>| {
                        let request_id = request
                            .extensions()
                            .get::<RequestId>()
                            .and_then(|id| id.header_value().to_str().ok())
                            .unwrap_or_else(|| {
                                warn!("failed to extract request ID from extensions");
                                "unknown"
                            });

                        let request_id_truncated = if request_id.len() <= 128 {
                            request_id
                        } else {
                            &request_id[..request_id.floor_char_boundary(128)]
                        };

                        info_span!(
                            "request",
                            method = %request.method(),
                            uri = %request.uri(),
                            request_id = %request_id_truncated,
                        )
                    }),
                )
                .layer(
                    ServiceBuilder::new()
                        .layer(HandleErrorLayer::new(handle_timeout_error))
                        .timeout(application.settings.server.timeout),
                )
                .propagate_x_request_id(),
        )
        .method_not_allowed_fallback(http_method_not_allowed)
        .fallback(http_not_found)
        .with_state(application)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        routing::get,
    };
    use std::time::Duration;
    use tower::ServiceExt;

    #[tokio::test]
    async fn should_return_timeout_for_slow_route() {
        let slow_handler = || async {
            tokio::time::sleep(Duration::from_secs(2)).await;
        };

        let router = Router::new().route("/slow", get(slow_handler)).layer(
            ServiceBuilder::new().layer(
                ServiceBuilder::new()
                    .layer(HandleErrorLayer::new(handle_timeout_error))
                    .timeout(Duration::from_secs(1)),
            ),
        );

        let response = router
            .oneshot(Request::builder().uri("/slow").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::GATEWAY_TIMEOUT);
    }
}
