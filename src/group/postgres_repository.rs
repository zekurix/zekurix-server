use async_trait::async_trait;
use sqlx::PgPool;
use tracing::{error, instrument};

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
        if !group.members().is_empty() {
            return Err(Error::InternalError(anyhow::anyhow!(
                "cannot create a group with members"
            )));
        }

        sqlx::query("INSERT INTO groups (id) VALUES ($1)")
            .bind(group.id())
            .execute(&self.pool)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to insert group");
                Error::InternalError(err.into())
            })?;

        Ok(group)
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn get_group(&self, id: GroupId) -> Result<Group> {
        let rows = sqlx::query_as::<_, (Option<UserId>, Option<GroupId>)>(
            r#"
            SELECT gm.member_user_id, gm.member_group_id
            FROM groups AS g
            LEFT JOIN group_members AS gm ON gm.group_id = g.id
            WHERE g.id = $1
            ORDER BY gm.member_user_id, gm.member_group_id
            "#,
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| {
            error!(group_id = %id, error = ?err, "failed to get group");
            Error::InternalError(err.into())
        })?;

        if rows.is_empty() {
            return Err(Error::GroupNotFound(id));
        }

        let mut members = Vec::new();
        for (user_id, group_id) in rows {
            match (user_id, group_id) {
                (Some(id), None) => members.push(id.into()),
                (None, Some(id)) => members.push(id.into()),
                (None, None) => {
                    // The group has no members.
                    continue;
                }
                _ => {
                    // Invalid row: both member IDs are set.
                    return Err(Error::InternalError(anyhow::anyhow!(
                        "invalid member row for group_id {id}"
                    )));
                }
            }
        }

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
        sqlx::query(
            r#"
            INSERT INTO group_members (group_id, member_user_id, member_group_id)
            VALUES ($1, $2, $3)
            ON CONFLICT DO NOTHING
            "#,
        )
        .bind(id)
        .bind(member_id.as_user())
        .bind(member_id.as_group())
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if let Some(db_err) = err.as_database_error() {
                match db_err.constraint() {
                    Some("group_members_group_id_fkey") => {
                        return Error::GroupNotFound(id);
                    }
                    Some("group_members_member_user_id_fkey") => {
                        if let MemberId::User(user_id) = member_id {
                            return Error::UserNotFound(user_id);
                        }
                    }
                    Some("group_members_member_group_id_fkey") => {
                        if let MemberId::Group(group_id) = member_id {
                            return Error::GroupNotFound(group_id);
                        }
                    }
                    Some("no_self_membership" | "no_group_membership_cycles") => {
                        return Error::GroupMembershipCycle;
                    }
                    _ => {}
                }
            }
            error!(
                group_id = %id,
                member_id = %member_id,
                error = ?err,
                "failed to add group member"
            );
            Error::InternalError(err.into())
        })?;

        Ok(())
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn remove_member_from_group(&self, id: GroupId, member_id: MemberId) -> Result<()> {
        let (group_exists, member_exists) = sqlx::query_as::<_, (bool, bool)>(
            r#"
            WITH target AS (
                SELECT
                    EXISTS (SELECT 1 FROM groups WHERE id = $1) AS group_exists,
                    CASE
                        WHEN $2::UUID IS NOT NULL THEN
                            EXISTS (SELECT 1 FROM users WHERE id = $2)
                        ELSE
                            EXISTS (SELECT 1 FROM groups WHERE id = $3)
                    END AS member_exists
            ),
            deleted AS (
                DELETE FROM group_members
                WHERE group_id = $1 AND (member_user_id = $2 OR member_group_id = $3)
                RETURNING 1
            )
            SELECT target.group_exists, target.member_exists
            FROM target
            "#,
        )
        .bind(id)
        .bind(member_id.as_user())
        .bind(member_id.as_group())
        .fetch_one(&self.pool)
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

        if !group_exists {
            return Err(Error::GroupNotFound(id));
        }

        if !member_exists {
            return Err(match member_id {
                MemberId::User(user_id) => Error::UserNotFound(user_id),
                MemberId::Group(group_id) => Error::GroupNotFound(group_id),
            });
        }

        Ok(())
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_group_parents(&self, id: GroupId, recursive: bool) -> Result<Vec<GroupSummary>> {
        let rows = sqlx::query_as::<_, (GroupId, Option<GroupId>)>(
            r#"
            WITH RECURSIVE ancestors(id) AS (
                SELECT gm.group_id
                FROM group_members AS gm
                WHERE gm.member_group_id = $1

                UNION

                SELECT gm.group_id
                FROM group_members AS gm
                JOIN ancestors AS a ON gm.member_group_id = a.id
                WHERE $2
                )
            SELECT g.id, a.id
            FROM groups AS g
            LEFT JOIN ancestors AS a ON TRUE
            WHERE g.id = $1
            ORDER BY a.id
            "#,
        )
        .bind(id)
        .bind(recursive)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| {
            error!(group_id = %id, error = ?err, "failed to list group parents");
            Error::InternalError(err.into())
        })?;

        if rows.is_empty() {
            return Err(Error::GroupNotFound(id));
        }

        let groups = rows
            .into_iter()
            .filter_map(|(_, parent_id)| parent_id.map(GroupSummary::from_parts))
            .collect();

        Ok(groups)
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list_user_groups(&self, id: UserId, recursive: bool) -> Result<Vec<GroupSummary>> {
        let rows = sqlx::query_as::<_, (UserId, Option<GroupId>)>(
            r#"
            WITH RECURSIVE memberships(id) AS (
                SELECT gm.group_id
                FROM group_members AS gm
                WHERE gm.member_user_id = $1

                UNION

                SELECT gm.group_id
                FROM group_members AS gm
                JOIN memberships AS m ON gm.member_group_id = m.id
                WHERE $2
            )
            SELECT u.id, m.id
            FROM users AS u
            LEFT JOIN memberships AS m ON TRUE
            WHERE u.id = $1
            ORDER BY m.id
            "#,
        )
        .bind(id)
        .bind(recursive)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| {
            error!(user_id = %id, error = ?err, "failed to list user groups");
            Error::InternalError(err.into())
        })?;

        if rows.is_empty() {
            return Err(Error::UserNotFound(id));
        }

        let groups = rows
            .into_iter()
            .filter_map(|(_, group_id)| group_id.map(GroupSummary::from_parts))
            .collect();

        Ok(groups)
    }
}
