use axum::{
    extract::rejection::{JsonRejection, PathRejection},
    http::{
        Method, StatusCode, Uri,
        header::{self, HeaderValue},
    },
    response::{IntoResponse, Response},
};
use problem_details::ProblemDetails;
use thiserror::Error;

use crate::authorization::{Permission, RoleId, RoleName};
use crate::group::{GroupId, MemberId};
use crate::identity::{Identity, Issuer, Subject};
use crate::user::UserId;

#[derive(Debug, Error)]
pub enum Error {
    #[error("internal error")]
    InternalError(#[source] anyhow::Error),

    #[error("environment variable '{0}' missing")]
    MissingEnvironmentVariable(String),

    #[error("environment variable '{0}' invalid")]
    InvalidEnvironmentVariable(String),

    #[error("Resource '{0}' not found.")]
    HttpNotFound(Uri),

    #[error("HTTP method '{method}' not allowed for URI '{uri}'")]
    HttpMethodNotAllowed { uri: Uri, method: Method },

    #[error("gateway timeout")]
    HttpGatewayTimeout,

    #[error("forbidden")]
    Forbidden,

    #[error("setting '{setting}' invalid: {reason}")]
    InvalidSettings { setting: String, reason: String },

    #[error("identity '{0}' already exists")]
    IdentityAlreadyExists(Identity),

    #[error("identity '{subject}@{issuer}' not found")]
    IdentityNotFound { issuer: Issuer, subject: Subject },

    #[error("user '{0}' not found")]
    UserNotFound(UserId),

    #[error("issuer '{0}' invalid")]
    InvalidIssuer(String),

    #[error("subject '{0}' invalid")]
    InvalidSubject(String),

    #[error("JSON error")]
    Json(#[from] JsonRejection),

    #[error("path error")]
    Path(#[from] PathRejection),

    #[error("invalid query: {0}")]
    InvalidQuery(String),

    #[error("authentication required")]
    AuthenticationRequired,

    #[error("invalid authorization header")]
    InvalidAuthorizationHeader,

    #[error("invalid token")]
    InvalidToken,

    #[error("failed to load JWKS")]
    JwksLoadFailed(#[source] anyhow::Error),

    #[error("invalid JWK")]
    InvalidJwk(#[source] anyhow::Error),

    #[error("invalid permission: {0}")]
    InvalidPermission(String),

    #[error("duplicate permission: {0}")]
    DuplicatePermission(Permission),

    #[error("invalid role name: '{0}'")]
    InvalidRoleName(String),

    #[error("role '{0}' already exists")]
    RoleAlreadyExists(RoleName),

    #[error("role '{0}' not found")]
    RoleNotFound(RoleId),

    #[error("cannot remove the last super-admin")]
    CannotRemoveLastSuperAdmin,

    #[error("group '{0}' not found")]
    GroupNotFound(GroupId),

    #[error("duplicate member: {0}")]
    DuplicateMember(MemberId),

    #[error("group membership cycle detected")]
    GroupMembershipCycle,
}

pub type Result<T> = std::result::Result<T, Error>;

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let problem = ProblemDetails::from(self);
        let is_unauthorized = problem.status == Some(StatusCode::UNAUTHORIZED);
        let mut response = problem.into_response();

        if is_unauthorized {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }

        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case(Error::AuthenticationRequired ; "authentication required")]
    #[test_case(Error::InvalidAuthorizationHeader ; "invalid authorization header")]
    #[test_case(Error::InvalidToken ; "invalid token")]
    fn test_unauthorized_error_includes_www_authenticate_header(error: Error) {
        let response = error.into_response();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(response.headers().contains_key(header::WWW_AUTHENTICATE));
        assert_eq!(
            response.headers().get(header::WWW_AUTHENTICATE).unwrap(),
            "Bearer"
        );
    }

    #[test]
    fn test_non_unauthorized_error_no_www_authenticate_header() {
        let error = Error::InternalError(anyhow::anyhow!("error"));
        let response = error.into_response();

        assert_ne!(response.status(), StatusCode::UNAUTHORIZED);
        assert!(!response.headers().contains_key(header::WWW_AUTHENTICATE));
    }
}
