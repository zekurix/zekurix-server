use async_trait::async_trait;
use sqlx::PgPool;
use tracing::{error, instrument};

use crate::database::postgres::UNIQUE_VIOLATION;
use crate::error::{Error, Result};
use crate::router::{Page, Pagination};
use crate::user::UserId;

use super::{Group, GroupId, GroupSummary, MemberId, repository::GroupRepository};

pub struct PostgresGroupRepository {
    pool: PgPool,
}

impl PostgresGroupRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl GroupRepository for PostgresGroupRepository {
    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn create_group(&self, group: Group) -> Result<Group> {
        let group = Group::try_from_parts(group.id(), group.members().to_vec())?;
        let mut tx = self.pool.begin().await.map_err(|err| {
            error!(error = ?err, "failed to begin group transaction");
            Error::InternalError(err.into())
        })?;

        sqlx::query("INSERT INTO groups (id) VALUES ($1)")
            .bind(group.id())
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to insert group");
                Error::InternalError(err.into())
            })?;

        for member in group.members() {
            let (member_user_id, member_group_id) = match member {
                MemberId::User(id) => (Some(*id), None),
                MemberId::Group(id) => (None, Some(*id)),
            };
            sqlx::query(
                r#"
                INSERT INTO group_members (group_id, member_user_id, member_group_id)
                VALUES ($1, $2, $3)
                "#,
            )
            .bind(group.id())
            .bind(member_user_id)
            .bind(member_group_id)
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                if err
                    .as_database_error()
                    .and_then(|err| err.code())
                    .is_some_and(|code| code == UNIQUE_VIOLATION)
                {
                    Error::DuplicateMember(*member)
                } else {
                    error!(error = ?err, "failed to insert group member");
                    Error::InternalError(err.into())
                }
            })?;
        }

        tx.commit().await.map_err(|err| {
            error!(error = ?err, "failed to commit group");
            Error::InternalError(err.into())
        })?;

        Ok(group)
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn get_group(&self, id: GroupId) -> Result<Group> {
        sqlx::query_scalar::<_, GroupId>("SELECT id FROM groups WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to select group");
                Error::InternalError(err.into())
            })?
            .ok_or(Error::GroupNotFound(id))?;

        let rows = sqlx::query_as::<_, (Option<UserId>, Option<GroupId>)>(
            r#"
            SELECT member_user_id, member_group_id
            FROM group_members
            WHERE group_id = $1
            ORDER BY member_user_id, member_group_id
            "#,
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| {
            error!(group_id = %id, error = ?err, "failed to select group members");
            Error::InternalError(err.into())
        })?;

        let members = rows
            .into_iter()
            .map(|(user_id, group_id)| match (user_id, group_id) {
                (Some(user_id), None) => MemberId::User(user_id),
                (None, Some(group_id)) => MemberId::Group(group_id),
                _ => unreachable!("group_members exactly_one_member constraint"),
            })
            .collect();

        Ok(Group::from_parts(id, members))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_groups(&self, pagination: Pagination) -> Result<Page<GroupSummary>> {
        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM groups")
            .fetch_one(&self.pool)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to count groups");
                Error::InternalError(err.into())
            })?;

        let ids = sqlx::query_scalar::<_, GroupId>(
            "SELECT id FROM groups ORDER BY id LIMIT $1 OFFSET $2",
        )
        .bind(i64::from(pagination.limit))
        .bind(i64::from(pagination.offset))
        .fetch_all(&self.pool)
        .await
        .map_err(|err| {
            error!(error = ?err, "failed to list groups");
            Error::InternalError(err.into())
        })?;

        let groups = ids.into_iter().map(GroupSummary::from_parts).collect();
        let total = u64::try_from(total).map_err(|err| {
            error!(error = ?err, "group count is out of range");
            Error::InternalError(err.into())
        })?;

        Ok(Page::new(groups, pagination, total))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn delete_group(&self, id: GroupId) -> Result<()> {
        let result = sqlx::query("DELETE FROM groups WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|err| {
                error!(group_id = %id, error = ?err, "failed to delete group");
                Error::InternalError(err.into())
            })?;

        if result.rows_affected() == 0 {
            return Err(Error::GroupNotFound(id));
        }

        Ok(())
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn add_member_to_group(&self, id: GroupId, member_id: MemberId) -> Result<()> {
        let (member_user_id, member_group_id) = match member_id {
            MemberId::User(member_id) => (Some(member_id), None),
            MemberId::Group(member_id) => (None, Some(member_id)),
        };
        let result = sqlx::query(
            r#"
            INSERT INTO group_members (group_id, member_user_id, member_group_id)
            VALUES ($1, $2, $3)
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(id)
        .bind(member_user_id)
        .bind(member_group_id)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            error!(
                group_id = %id,
                member_id = %member_id,
                error = ?err,
                "failed to add group member"
            );
            Error::InternalError(err.into())
        })?;

        if result.rows_affected() == 0 {
            return Err(Error::DuplicateMember(member_id));
        }

        Ok(())
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn remove_member_from_group(&self, id: GroupId, member_id: MemberId) -> Result<()> {
        let (member_user_id, member_group_id) = match member_id {
            MemberId::User(member_id) => (Some(member_id), None),
            MemberId::Group(member_id) => (None, Some(member_id)),
        };
        let result = sqlx::query(
            r#"
            DELETE FROM group_members
            WHERE group_id = $1
              AND (($2::UUID IS NOT NULL AND member_user_id = $2)
                OR ($3::UUID IS NOT NULL AND member_group_id = $3))
            "#,
        )
        .bind(id)
        .bind(member_user_id)
        .bind(member_group_id)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            error!(
                group_id = %id,
                member_id = %member_id,
                error = ?err,
                "failed to remove group member"
            );
            Error::InternalError(err.into())
        })?;

        if result.rows_affected() == 0 {
            sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM groups WHERE id = $1)")
                .bind(id)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| {
                    error!(group_id = %id, error = ?err, "failed to check group");
                    Error::InternalError(err.into())
                })?
                .then_some(())
                .ok_or(Error::GroupNotFound(id))?;
        }

        Ok(())
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_group_parents(&self, id: GroupId, recursive: bool) -> Result<Vec<GroupSummary>> {
        let exists =
            sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM groups WHERE id = $1)")
                .bind(id)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| {
                    error!(group_id = %id, error = ?err, "failed to check group");
                    Error::InternalError(err.into())
                })?;
        if !exists {
            return Err(Error::GroupNotFound(id));
        }

        let ids = if recursive {
            sqlx::query_scalar::<_, GroupId>(
                r#"
                WITH RECURSIVE ancestors(id) AS (
                    SELECT group_id
                    FROM group_members
                    WHERE member_group_id = $1
                    UNION
                    SELECT gm.group_id
                    FROM group_members AS gm
                    JOIN ancestors AS a ON gm.member_group_id = a.id
                )
                SELECT DISTINCT id FROM ancestors ORDER BY id
                "#,
            )
            .bind(id)
            .fetch_all(&self.pool)
            .await
        } else {
            sqlx::query_scalar::<_, GroupId>(
                r#"
                SELECT DISTINCT group_id
                FROM group_members
                WHERE member_group_id = $1
                ORDER BY group_id
                "#,
            )
            .bind(id)
            .fetch_all(&self.pool)
            .await
        }
        .map_err(|err| {
            error!(group_id = %id, error = ?err, "failed to list group parents");
            Error::InternalError(err.into())
        })?;

        Ok(ids.into_iter().map(GroupSummary::from_parts).collect())
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_user_groups(&self, id: UserId, recursive: bool) -> Result<Vec<GroupSummary>> {
        let exists =
            sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM users WHERE id = $1)")
                .bind(id)
                .fetch_one(&self.pool)
                .await
                .map_err(|err| {
                    error!(user_id = %id, error = ?err, "failed to check user");
                    Error::InternalError(err.into())
                })?;
        if !exists {
            return Err(Error::UserNotFound(id));
        }

        let ids = if recursive {
            sqlx::query_scalar::<_, GroupId>(
                r#"
                WITH RECURSIVE memberships(id) AS (
                    SELECT group_id
                    FROM group_members
                    WHERE member_user_id = $1
                    UNION
                    SELECT gm.member_group_id
                    FROM group_members AS gm
                    JOIN memberships AS m ON gm.group_id = m.id
                    WHERE gm.member_group_id IS NOT NULL
                )
                SELECT DISTINCT id FROM memberships ORDER BY id
                "#,
            )
            .bind(id)
            .fetch_all(&self.pool)
            .await
        } else {
            sqlx::query_scalar::<_, GroupId>(
                r#"
                SELECT DISTINCT group_id
                FROM group_members
                WHERE member_user_id = $1
                ORDER BY group_id
                "#,
            )
            .bind(id)
            .fetch_all(&self.pool)
            .await
        }
        .map_err(|err| {
            error!(user_id = %id, error = ?err, "failed to list user groups");
            Error::InternalError(err.into())
        })?;

        Ok(ids.into_iter().map(GroupSummary::from_parts).collect())
    }
}
