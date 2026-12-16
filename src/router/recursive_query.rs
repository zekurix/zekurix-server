use axum::{extract::FromRequestParts, http::request::Parts};
use serde::Deserialize;

use crate::error::Error;
use crate::router::api_query::ApiQuery;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RecursiveQuery(pub bool);

#[derive(Deserialize)]
struct RecursiveParams {
    #[serde(default)]
    recursive: bool,
}

impl<S> FromRequestParts<S> for RecursiveQuery
where
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ApiQuery(query) = ApiQuery::<RecursiveParams>::from_request_parts(parts, state).await?;

        Ok(Self(query.recursive))
    }
}

#[cfg(test)]
mod tests {
    use axum::http::Request;

    use super::*;

    async fn extract_recursive(uri: &str) -> Result<RecursiveQuery, Error> {
        let request = Request::builder().uri(uri).body(()).unwrap();
        let (mut parts, _) = request.into_parts();

        RecursiveQuery::from_request_parts(&mut parts, &()).await
    }

    #[tokio::test]
    async fn missing_recursive_defaults_to_false() {
        assert_eq!(extract_recursive("/").await.unwrap(), RecursiveQuery(false));
    }

    #[tokio::test]
    async fn explicit_false_extracts_as_false() {
        assert_eq!(
            extract_recursive("/?recursive=false").await.unwrap(),
            RecursiveQuery(false)
        );
    }

    #[tokio::test]
    async fn explicit_true_extracts_as_true() {
        assert_eq!(
            extract_recursive("/?recursive=true").await.unwrap(),
            RecursiveQuery(true)
        );
    }

    #[tokio::test]
    async fn ignores_other_query_parameters() {
        assert_eq!(
            extract_recursive("/?recursive=true&other=value")
                .await
                .unwrap(),
            RecursiveQuery(true)
        );
    }

    #[tokio::test]
    async fn invalid_recursive_value_is_rejected() {
        let result = extract_recursive("/?recursive=yes").await;

        assert!(matches!(result, Err(Error::InvalidQuery(_))));
    }
}
