use axum::{extract::rejection::JsonRejection, http::StatusCode};
use problem_details::ProblemDetails;

use super::{Error, problem_type};

fn internal_server_error() -> ProblemDetails {
    ProblemDetails::new()
        .with_type(problem_type::INTERNAL_SERVER_ERROR.as_uri())
        .with_title("Internal Server Error")
        .with_status(StatusCode::INTERNAL_SERVER_ERROR)
        .with_detail("An unexpected internal server error occurred.")
}

impl From<Error> for ProblemDetails {
    fn from(error: Error) -> Self {
        match error {
            Error::HttpNotFound(uri) => ProblemDetails::new()
                .with_type(problem_type::http::NOT_FOUND.as_uri())
                .with_title("Resource Not Found")
                .with_status(StatusCode::NOT_FOUND)
                .with_detail(format!("Resource '{uri}' was not found.")),

            Error::HttpMethodNotAllowed { uri, method } => ProblemDetails::new()
                .with_type(problem_type::http::METHOD_NOT_ALLOWED.as_uri())
                .with_title("Method Not Allowed")
                .with_status(StatusCode::METHOD_NOT_ALLOWED)
                .with_detail(format!(
                    "HTTP method '{method}' not allowed for URI '{uri}'"
                )),

            Error::HttpGatewayTimeout => ProblemDetails::new()
                .with_type(problem_type::http::GATEWAY_TIMEOUT.as_uri())
                .with_title("Gateway Timeout")
                .with_status(StatusCode::GATEWAY_TIMEOUT)
                .with_detail("Gateway timed out."),

            Error::Forbidden => ProblemDetails::new()
                .with_type(problem_type::http::FORBIDDEN.as_uri())
                .with_title("Forbidden")
                .with_status(StatusCode::FORBIDDEN)
                .with_detail("You do not have permission to access this resource."),

            Error::IdentityAlreadyExists(identity) => ProblemDetails::new()
                .with_type(problem_type::user::ALREADY_EXISTS.as_uri())
                .with_title("User Already Exists")
                .with_status(StatusCode::CONFLICT)
                .with_detail(format!(
                    "An account associated with identity '{identity}' already exists."
                )),

            Error::UserNotFound(id) => ProblemDetails::new()
                .with_type(problem_type::user::NOT_FOUND.as_uri())
                .with_title("User Not Found")
                .with_status(StatusCode::NOT_FOUND)
                .with_detail(format!("User '{id}' was not found.")),

            Error::InvalidIssuer(_) => ProblemDetails::new()
                .with_type(problem_type::identity::INVALID_ISSUER.as_uri())
                .with_title("Invalid Identity Issuer")
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .with_detail("The identity issuer is invalid."),

            Error::InvalidSubject(_) => ProblemDetails::new()
                .with_type(problem_type::identity::INVALID_SUBJECT.as_uri())
                .with_title("Invalid Identity Subject")
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .with_detail("The identity subject is invalid."),

            Error::Json(rejection) => match rejection {
                JsonRejection::JsonDataError(_) => ProblemDetails::new()
                    .with_type(problem_type::json::DATA_ERROR.as_uri())
                    .with_title("JSON rejection: data error")
                    .with_status(rejection.status())
                    .with_detail(rejection.body_text()),

                JsonRejection::JsonSyntaxError(_) => ProblemDetails::new()
                    .with_type(problem_type::json::SYNTAX_ERROR.as_uri())
                    .with_title("JSON rejection: syntax error")
                    .with_status(rejection.status())
                    .with_detail(rejection.body_text()),

                JsonRejection::MissingJsonContentType(_) => ProblemDetails::new()
                    .with_type(problem_type::json::MISSING_CONTENT_TYPE.as_uri())
                    .with_title("JSON rejection: missing content type")
                    .with_status(rejection.status())
                    .with_detail(rejection.body_text()),

                JsonRejection::BytesRejection(_) => ProblemDetails::new()
                    .with_type(problem_type::json::BYTES_REJECTION.as_uri())
                    .with_title("JSON rejection: bytes rejection")
                    .with_status(rejection.status())
                    .with_detail(rejection.body_text()),

                _ => internal_server_error(),
            },

            Error::Path(rejection) => ProblemDetails::new()
                .with_type(problem_type::path::REJECTION.as_uri())
                .with_title("Path rejection")
                .with_status(rejection.status())
                .with_detail(rejection.body_text()),

            Error::InvalidQuery(reason) => ProblemDetails::new()
                .with_type(problem_type::query::INVALID.as_uri())
                .with_title("Invalid query")
                .with_status(StatusCode::BAD_REQUEST)
                .with_detail(reason),

            Error::AuthenticationRequired => ProblemDetails::new()
                .with_type(problem_type::http::UNAUTHORIZED.as_uri())
                .with_title("Authentication required")
                .with_status(StatusCode::UNAUTHORIZED)
                .with_detail("Authentication is required to access this resource."),

            Error::InvalidAuthorizationHeader => ProblemDetails::new()
                .with_type(problem_type::http::UNAUTHORIZED.as_uri())
                .with_title("Invalid Authorization Header")
                .with_status(StatusCode::UNAUTHORIZED)
                .with_detail("The Authorization header is invalid."),

            Error::InvalidToken => ProblemDetails::new()
                .with_type(problem_type::http::UNAUTHORIZED.as_uri())
                .with_title("Invalid Token")
                .with_status(StatusCode::UNAUTHORIZED)
                .with_detail("The access token is invalid."),

            Error::InvalidRoleName(_) => ProblemDetails::new()
                .with_type(problem_type::role::INVALID_NAME.as_uri())
                .with_title("Invalid Role Name")
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .with_detail("The role name is invalid."),

            Error::RoleAlreadyExists(role_name) => ProblemDetails::new()
                .with_type(problem_type::role::ALREADY_EXISTS.as_uri())
                .with_title("Role Already Exists")
                .with_status(StatusCode::CONFLICT)
                .with_detail(format!("A role named '{role_name}' already exists.")),

            Error::RoleNotFound(id) => ProblemDetails::new()
                .with_type(problem_type::role::NOT_FOUND.as_uri())
                .with_title("Role Not Found")
                .with_status(StatusCode::NOT_FOUND)
                .with_detail(format!("Role '{id}' was not found.")),

            Error::CannotRemoveLastSuperAdmin => ProblemDetails::new()
                .with_type(problem_type::role::CANNOT_REMOVE_LAST_SUPER_ADMIN.as_uri())
                .with_title("Cannot Remove Last Super-Admin")
                .with_status(StatusCode::CONFLICT)
                .with_detail("The last super-admin cannot be removed."),

            Error::GroupNotFound(id) => ProblemDetails::new()
                .with_type(problem_type::group::NOT_FOUND.as_uri())
                .with_title("Group Not Found")
                .with_status(StatusCode::NOT_FOUND)
                .with_detail(format!("Group '{id}' was not found.")),

            Error::InvalidPermission(permission) => ProblemDetails::new()
                .with_type(problem_type::permission::INVALID.as_uri())
                .with_title("Invalid Permission")
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .with_detail(format!("The permission '{permission}' is invalid.")),

            Error::DuplicatePermission(permission) => ProblemDetails::new()
                .with_type(problem_type::permission::DUPLICATE.as_uri())
                .with_title("Duplicate Permission")
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .with_detail(format!("The permission '{permission}' is duplicated.")),

            Error::DuplicateMember(member_id) => ProblemDetails::new()
                .with_type(problem_type::group::DUPLICATE_MEMBER.as_uri())
                .with_title("Duplicate GroupMember")
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .with_detail(format!("The group member '{member_id}' is duplicated.")),

            Error::GroupMembershipCycle => ProblemDetails::new()
                .with_type(problem_type::group::MEMBERSHIP_CYCLE.as_uri())
                .with_title("Group Membership Cycle")
                .with_status(StatusCode::CONFLICT)
                .with_detail(
                    "Adding this group member would create a membership cycle.".to_string(),
                ),

            _ => internal_server_error(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authorization::{Permission, RoleId, RoleName};
    use crate::group::{GroupId, MemberId};
    use crate::identity::{Identity, Issuer, Subject};
    use crate::user::UserId;

    use axum::{
        body::Body,
        extract::{
            FromRequest, Json,
            rejection::{MissingPathParams, PathRejection},
        },
        http::{Method, Request, Uri},
    };
    use test_case::test_case;

    #[test]
    fn http_not_found_maps_to_not_found() {
        let uri = "/invalid/route".parse::<Uri>().unwrap();
        let error = Error::HttpNotFound(uri);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::http::NOT_FOUND.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Resource Not Found".to_string()));
        assert_eq!(problem.status, Some(StatusCode::NOT_FOUND));
        assert_eq!(
            problem.detail,
            Some("Resource '/invalid/route' was not found.".to_string())
        );
    }

    #[test]
    fn http_method_not_allowed_maps_to_method_not_allowed() {
        let error = Error::HttpMethodNotAllowed {
            uri: "/health".parse::<Uri>().unwrap(),
            method: "POST".parse::<Method>().unwrap(),
        };
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::http::METHOD_NOT_ALLOWED.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Method Not Allowed".to_string()));
        assert_eq!(problem.status, Some(StatusCode::METHOD_NOT_ALLOWED));
        assert_eq!(
            problem.detail,
            Some("HTTP method 'POST' not allowed for URI '/health'".to_string())
        );
    }

    #[test]
    fn http_gateway_timeout_maps_to_gateway_timeout() {
        let error = Error::HttpGatewayTimeout;
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::http::GATEWAY_TIMEOUT.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Gateway Timeout".to_string()));
        assert_eq!(problem.status, Some(StatusCode::GATEWAY_TIMEOUT));
        assert_eq!(problem.detail, Some("Gateway timed out.".to_string()));
    }

    #[test]
    fn forbidden_maps_to_forbidden() {
        let error = Error::Forbidden;
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::http::FORBIDDEN.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Forbidden".to_string()));
        assert_eq!(problem.status, Some(StatusCode::FORBIDDEN));
        assert_eq!(
            problem.detail,
            Some("You do not have permission to access this resource.".to_string())
        );
    }

    #[tokio::test]
    async fn json_data_error_maps_to_unprocessable_entity() {
        let rejection = Json::<String>::from_request(
            Request::builder()
                .header("content-type", "application/json")
                .body(Body::from("42"))
                .unwrap(),
            &(),
        )
        .await
        .unwrap_err();
        let error = Error::from(rejection);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::json::DATA_ERROR.as_uri()
            ))
        );
        assert_eq!(
            problem.title,
            Some("JSON rejection: data error".to_string())
        );
        assert_eq!(problem.status, Some(StatusCode::UNPROCESSABLE_ENTITY));
        assert!(problem.detail.is_some_and(|s| !s.is_empty()));
    }

    #[tokio::test]
    async fn json_syntax_error_maps_to_bad_request() {
        let rejection = Json::<String>::from_request(
            Request::builder()
                .header("content-type", "application/json")
                .body(Body::from("not a json"))
                .unwrap(),
            &(),
        )
        .await
        .unwrap_err();
        let error = Error::from(rejection);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::json::SYNTAX_ERROR.as_uri()
            ))
        );
        assert_eq!(
            problem.title,
            Some("JSON rejection: syntax error".to_string())
        );
        assert_eq!(problem.status, Some(StatusCode::BAD_REQUEST));
        assert!(problem.detail.is_some_and(|s| !s.is_empty()));
    }

    #[test]
    fn json_missing_content_type_maps_to_unsupported_media_type() {
        let rejection = JsonRejection::MissingJsonContentType(Default::default());
        let error = Error::from(rejection);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::json::MISSING_CONTENT_TYPE.as_uri()
            ))
        );
        assert_eq!(
            problem.title,
            Some("JSON rejection: missing content type".to_string())
        );
        assert_eq!(problem.status, Some(StatusCode::UNSUPPORTED_MEDIA_TYPE));
        assert!(problem.detail.is_some_and(|s| !s.is_empty()));
    }

    #[tokio::test]
    async fn json_bytes_rejection_maps_to_bad_request() {
        let rejection = Json::<String>::from_request(
            Request::builder()
                .header("content-type", "application/json")
                .body(Body::from_stream(tokio_stream::once(Err::<
                    axum::body::Bytes,
                    _,
                >(
                    std::io::Error::other("body read failed"),
                ))))
                .unwrap(),
            &(),
        )
        .await
        .unwrap_err();
        let error = Error::from(rejection);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::json::BYTES_REJECTION.as_uri()
            ))
        );
        assert_eq!(
            problem.title,
            Some("JSON rejection: bytes rejection".to_string())
        );
        assert_eq!(problem.status, Some(StatusCode::BAD_REQUEST));
        assert!(problem.detail.is_some_and(|s| !s.is_empty()));
    }

    #[test]
    fn path_rejection_maps_to_internal_server_error() {
        let rejection = PathRejection::MissingPathParams(MissingPathParams::default());
        let error = Error::Path(rejection);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::path::REJECTION.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Path rejection".to_string()));
        assert_eq!(problem.status, Some(StatusCode::INTERNAL_SERVER_ERROR));
        assert!(problem.detail.is_some_and(|s| !s.is_empty()));
    }

    #[test]
    fn invalid_query_maps_to_bad_request() {
        let error = Error::InvalidQuery("pagination limit must be greater than zero".to_owned());
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::query::INVALID.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Invalid query".to_string()));
        assert_eq!(problem.status, Some(StatusCode::BAD_REQUEST));
        assert_eq!(
            problem.detail,
            Some("pagination limit must be greater than zero".to_owned())
        );
    }

    #[test]
    fn identity_already_exists_maps_to_conflict() {
        let identity = Identity::new(
            Issuer::new("https://auth.example.com/my-issuer").unwrap(),
            Subject::new("Alice").unwrap(),
            UserId::new(),
        );
        let error = Error::IdentityAlreadyExists(identity);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::user::ALREADY_EXISTS.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("User Already Exists".to_string()));
        assert_eq!(problem.status, Some(StatusCode::CONFLICT));
        assert_eq!(
            problem.detail,
            Some("An account associated with identity 'Alice@https://auth.example.com/my-issuer' already exists.".to_string())
        );
    }

    #[test]
    fn authentication_required_maps_to_unauthorized() {
        let error = Error::AuthenticationRequired;
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::http::UNAUTHORIZED.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Authentication required".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNAUTHORIZED));
        assert_eq!(
            problem.detail,
            Some("Authentication is required to access this resource.".to_string())
        );
    }

    #[test]
    fn invalid_authorization_header_maps_to_unauthorized() {
        let error = Error::InvalidAuthorizationHeader;
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::http::UNAUTHORIZED.as_uri()
            ))
        );
        assert_eq!(
            problem.title,
            Some("Invalid Authorization Header".to_string())
        );
        assert_eq!(problem.status, Some(StatusCode::UNAUTHORIZED));
        assert_eq!(
            problem.detail,
            Some("The Authorization header is invalid.".to_string())
        );
    }

    #[test]
    fn invalid_token_maps_to_unauthorized() {
        let error = Error::InvalidToken;
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::http::UNAUTHORIZED.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Invalid Token".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNAUTHORIZED));
        assert_eq!(
            problem.detail,
            Some("The access token is invalid.".to_string())
        );
    }

    #[test]
    fn invalid_issuer_maps_to_unprocessable_entity() {
        let error = Error::InvalidIssuer("Invalid Issuer".to_string());
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::identity::INVALID_ISSUER.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Invalid Identity Issuer".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNPROCESSABLE_ENTITY));
        assert_eq!(
            problem.detail,
            Some("The identity issuer is invalid.".to_string())
        );
    }

    #[test]
    fn invalid_subject_maps_to_unprocessable_entity() {
        let error = Error::InvalidSubject("Invalid Subject".to_string());
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::identity::INVALID_SUBJECT.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Invalid Identity Subject".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNPROCESSABLE_ENTITY));
        assert_eq!(
            problem.detail,
            Some("The identity subject is invalid.".to_string())
        );
    }

    #[test]
    fn invalid_role_name_maps_to_unprocessable_entity() {
        let error = Error::InvalidRoleName("Invalid Role Name".to_string());
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::role::INVALID_NAME.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Invalid Role Name".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNPROCESSABLE_ENTITY));
        assert_eq!(
            problem.detail,
            Some("The role name is invalid.".to_string())
        );
    }

    #[test]
    fn invalid_permission_maps_to_unprocessable_entity() {
        let error = Error::InvalidPermission("permission:invalid".to_string());
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::permission::INVALID.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Invalid Permission".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNPROCESSABLE_ENTITY));
        assert_eq!(
            problem.detail,
            Some("The permission 'permission:invalid' is invalid.".to_string())
        );
    }

    #[test]
    fn duplicate_permission_maps_to_unprocessable_entity() {
        let error = Error::DuplicatePermission(Permission::RolesRead);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::permission::DUPLICATE.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Duplicate Permission".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNPROCESSABLE_ENTITY));
        assert_eq!(
            problem.detail,
            Some("The permission 'roles:read' is duplicated.".to_string())
        );
    }

    #[test]
    fn role_already_exists_maps_to_conflict() {
        let name = RoleName::new("admin").unwrap();
        let error = Error::RoleAlreadyExists(name.clone());
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::role::ALREADY_EXISTS.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Role Already Exists".to_string()));
        assert_eq!(problem.status, Some(StatusCode::CONFLICT));
        assert_eq!(
            problem.detail,
            Some(format!("A role named '{name}' already exists."))
        );
    }

    #[test]
    fn role_not_found_maps_to_not_found() {
        let id = RoleId::new();
        let error = Error::RoleNotFound(id);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::role::NOT_FOUND.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Role Not Found".to_string()));
        assert_eq!(problem.status, Some(StatusCode::NOT_FOUND));
        assert_eq!(problem.detail, Some(format!("Role '{id}' was not found.")));
    }

    #[test]
    fn cannot_remove_last_super_admin_maps_to_conflict() {
        let error = Error::CannotRemoveLastSuperAdmin;
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::role::CANNOT_REMOVE_LAST_SUPER_ADMIN.as_uri()
            ))
        );
        assert_eq!(
            problem.title,
            Some("Cannot Remove Last Super-Admin".to_string())
        );
        assert_eq!(problem.status, Some(StatusCode::CONFLICT));
        assert_eq!(
            problem.detail,
            Some("The last super-admin cannot be removed.".to_string())
        );
    }

    #[test]
    fn user_not_found_maps_to_not_found() {
        let id = UserId::new();
        let error = Error::UserNotFound(id);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::user::NOT_FOUND.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("User Not Found".to_string()));
        assert_eq!(problem.status, Some(StatusCode::NOT_FOUND));
        assert_eq!(problem.detail, Some(format!("User '{id}' was not found.")));
    }

    #[test]
    fn group_not_found_maps_to_not_found() {
        let id = GroupId::new();
        let error = Error::GroupNotFound(id);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::group::NOT_FOUND.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Group Not Found".to_string()));
        assert_eq!(problem.status, Some(StatusCode::NOT_FOUND));
        assert_eq!(problem.detail, Some(format!("Group '{id}' was not found.")));
    }

    #[test]
    fn duplicate_member_maps_to_unprocessable_entity() {
        let member_id = MemberId::User(UserId::new());
        let error = Error::DuplicateMember(member_id);
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::group::DUPLICATE_MEMBER.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Duplicate GroupMember".to_string()));
        assert_eq!(problem.status, Some(StatusCode::UNPROCESSABLE_ENTITY));
        assert_eq!(
            problem.detail,
            Some(format!("The group member '{member_id}' is duplicated."))
        );
    }

    #[test]
    fn group_membership_cycle_maps_to_conflict() {
        let error = Error::GroupMembershipCycle;
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::group::MEMBERSHIP_CYCLE.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Group Membership Cycle".to_string()));
        assert_eq!(problem.status, Some(StatusCode::CONFLICT));
        assert_eq!(
            problem.detail,
            Some("Adding this group member would create a membership cycle.".to_string())
        );
    }

    #[test_case(Error::InternalError(anyhow::anyhow!("error")); "internal server error")]
    #[test_case(Error::IdentityNotFound {
            issuer: Issuer::new("issuer").unwrap(),
            subject: Subject::new("subject").unwrap(),
        }; "identity not found")]
    #[test_case(Error::MissingEnvironmentVariable("ZEKURIX_DATABASE__PASSWORD".to_owned()); "missing environment variable")]
    #[test_case(Error::InvalidEnvironmentVariable("ZEKURIX_DATABASE__PASSWORD".to_owned()); "invalid environment variable")]
    #[test_case(Error::InvalidSettings {
            setting: "setting".to_owned(),
            reason: "reason".to_owned(),
        }; "invalid settings")]
    #[test_case(Error::JwksLoadFailed(anyhow::anyhow!("error")); "jwks load failed")]
    #[test_case(Error::InvalidJwk(anyhow::anyhow!("error")); "invalid jwk")]
    fn other_error_maps_to_internal_server_error(error: Error) {
        let problem = ProblemDetails::from(error);

        assert_eq!(
            problem.r#type,
            Some(problem_details::ProblemType::from(
                problem_type::INTERNAL_SERVER_ERROR.as_uri()
            ))
        );
        assert_eq!(problem.title, Some("Internal Server Error".to_string()));
        assert_eq!(problem.status, Some(StatusCode::INTERNAL_SERVER_ERROR));
        assert_eq!(
            problem.detail,
            Some("An unexpected internal server error occurred.".to_string())
        );
    }
}
