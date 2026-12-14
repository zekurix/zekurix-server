use async_trait::async_trait;
use sqlx::PgPool;
use tracing::instrument;

use crate::error::{Error, Result};
use crate::router::{Page, Pagination};
use crate::user::UserId;

use super::{Group, GroupId, GroupSummary, MemberId, repository::GroupRepository};

pub struct PostgresGroupRepository {
    _pool: PgPool,
}

impl PostgresGroupRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { _pool: pool }
    }
}

#[async_trait]
impl GroupRepository for PostgresGroupRepository {
    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn create_group(&self, _group: Group) -> Result<Group> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn get_group(&self, _id: GroupId) -> Result<Group> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_groups(&self, _pagination: Pagination) -> Result<Page<GroupSummary>> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn delete_group(&self, _id: GroupId) -> Result<()> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn add_member_to_group(&self, _id: GroupId, _member_id: MemberId) -> Result<()> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn remove_member_from_group(&self, _id: GroupId, _member_id: MemberId) -> Result<()> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_group_parents(
        &self,
        _id: GroupId,
        _recursive: bool,
    ) -> Result<Vec<GroupSummary>> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_user_groups(&self, _id: UserId, _recursive: bool) -> Result<Vec<GroupSummary>> {
        Err(Error::InternalError(anyhow::anyhow!("todo")))
    }
}
