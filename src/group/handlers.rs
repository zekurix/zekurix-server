use std::sync::Arc;

use axum::{
    Json,
    extract::State,
    http::{HeaderName, StatusCode, header},
    response::AppendHeaders,
};

use crate::Application;
use crate::error::Result;
use crate::router::{ApiPath, PaginationQuery, RecursiveQuery};

use super::GroupId;
use super::dto::{GroupResponse, GroupSummariesResponse, PaginatedGroupSummariesResponse};
use crate::user::UserId;

pub async fn create_group(
    State(application): State<Arc<Application>>,
) -> Result<(
    StatusCode,
    AppendHeaders<[(HeaderName, String); 1]>,
    Json<GroupResponse>,
)> {
    let group = application.services.group.create_group().await?;

    Ok((
        StatusCode::CREATED,
        AppendHeaders([(header::LOCATION, format!("/api/v1/groups/{}", group.id()))]),
        Json(group.into()),
    ))
}

pub async fn get_group(
    State(application): State<Arc<Application>>,
    ApiPath(id): ApiPath<GroupId>,
) -> Result<Json<GroupResponse>> {
    let group = application.services.group.get_group(id).await?;

    Ok(Json(group.into()))
}

pub async fn list_groups(
    State(application): State<Arc<Application>>,
    pagination: PaginationQuery,
) -> Result<Json<PaginatedGroupSummariesResponse>> {
    let groups = application
        .services
        .group
        .list_groups(pagination.into())
        .await?;

    Ok(Json(groups.into()))
}

pub async fn delete_group(
    State(application): State<Arc<Application>>,
    ApiPath(id): ApiPath<GroupId>,
) -> Result<StatusCode> {
    application.services.group.delete_group(id).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_group_member_to_group(
    State(application): State<Arc<Application>>,
    ApiPath((group_id, member_id)): ApiPath<(GroupId, GroupId)>,
) -> Result<StatusCode> {
    application
        .services
        .group
        .add_member_to_group(group_id, member_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_group_member_from_group(
    State(application): State<Arc<Application>>,
    ApiPath((group_id, member_id)): ApiPath<(GroupId, GroupId)>,
) -> Result<StatusCode> {
    application
        .services
        .group
        .remove_member_from_group(group_id, member_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn add_user_member_to_group(
    State(application): State<Arc<Application>>,
    ApiPath((group_id, member_id)): ApiPath<(GroupId, UserId)>,
) -> Result<StatusCode> {
    application
        .services
        .group
        .add_member_to_group(group_id, member_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_user_member_from_group(
    State(application): State<Arc<Application>>,
    ApiPath((group_id, member_id)): ApiPath<(GroupId, UserId)>,
) -> Result<StatusCode> {
    application
        .services
        .group
        .remove_member_from_group(group_id, member_id.into())
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_group_parents(
    State(application): State<Arc<Application>>,
    ApiPath(id): ApiPath<GroupId>,
    RecursiveQuery(recursive): RecursiveQuery,
) -> Result<Json<GroupSummariesResponse>> {
    let groups = application
        .services
        .group
        .list_group_parents(id, recursive)
        .await?;

    Ok(Json(groups.into()))
}
