use async_trait::async_trait;
use sqlx::PgPool;
use tracing::{error, instrument};

use crate::authorization::RoleId;
use crate::error::{Error, Result};
use crate::identity::Identity;
use crate::router::{Page, Pagination};

use super::{User, UserId, repository::UserRepository};

pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn create(&self, user: User, identity: Identity) -> Result<User> {
        // Begin the atomic transaction
        let mut tx = self.pool.begin().await.map_err(|err| {
            error!(error = ?err, "failed to start transaction");
            Error::InternalError(err.into())
        })?;

        // Insert new user in users table
        sqlx::query("INSERT INTO users (id) VALUES ($1)")
            .bind(user.id)
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to insert user");
                Error::InternalError(err.into())
            })?;

        // Insert the new identity for the newly created user
        let result = sqlx::query(
            "INSERT INTO identities (issuer, subject, user_id) VALUES ($1, $2, $3) ON CONFLICT (issuer, subject) DO NOTHING",
        )
        .bind(identity.issuer.clone())
        .bind(identity.subject.clone())
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .map_err(|err| {
            error!(error = ?err, "failed to insert identity");
            Error::InternalError(err.into())
        })?;

        if result.rows_affected() == 0 {
            return Err(Error::IdentityAlreadyExists(identity));
        }

        // Assign the anyone role to the newly created user
        let result = sqlx::query(
            "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE name = 'anyone'",
        )
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .map_err(|err| {
            error!(error = ?err, "failed to assign anyone role");
            Error::InternalError(err.into())
        })?;

        if result.rows_affected() != 1 {
            error!("anyone role not found");
            return Err(Error::InternalError(anyhow::anyhow!(
                "anyone role not found"
            )));
        }

        // Commit the atomic transaction
        tx.commit().await.map_err(|err| {
            error!(error = ?err, "failed to commit transaction");
            Error::InternalError(err.into())
        })?;

        Ok(user)
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn find(&self, id: UserId) -> Result<User> {
        sqlx::query_as::<_, User>("SELECT id FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to select user");
                Error::InternalError(err.into())
            })?
            .ok_or(Error::UserNotFound(id))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn list(&self, pagination: Pagination) -> Result<Page<User>> {
        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to count users");
                Error::InternalError(err.into())
            })?;

        let users =
            sqlx::query_as::<_, User>("SELECT id FROM users ORDER BY id LIMIT $1 OFFSET $2")
                .bind(i64::from(pagination.limit))
                .bind(i64::from(pagination.offset))
                .fetch_all(&self.pool)
                .await
                .map_err(|err| {
                    error!(error = ?err, "failed to list users");
                    Error::InternalError(err.into())
                })?;

        let total = u64::try_from(total).map_err(|err| {
            error!(error = ?err, "user count is out of range");
            Error::InternalError(err.into())
        })?;

        Ok(Page::new(users, pagination, total))
    }

    #[instrument(skip(self), level = "info", ret, err(level = "info"))]
    async fn delete(&self, id: UserId, super_admin_role_id: RoleId) -> Result<()> {
        let mut tx = self.pool.begin().await.map_err(|err| {
            error!(error = ?err, "failed to begin transaction");
            Error::InternalError(err.into())
        })?;

        // Serialize operations that could remove the last super-admin.
        sqlx::query("SELECT id FROM roles WHERE id = $1 FOR NO KEY UPDATE")
            .bind(super_admin_role_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to lock super-admin role");
                Error::InternalError(err.into())
            })?;

        let (is_super_admin, count) = sqlx::query_as::<_, (bool, i64)>(
            r#"
            SELECT
                EXISTS (
                    SELECT 1
                    FROM user_roles
                    WHERE user_id = $1 AND role_id = $2
                ),
                (
                    SELECT COUNT(*)
                    FROM user_roles
                    WHERE role_id = $2
                )
            "#,
        )
        .bind(id)
        .bind(super_admin_role_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|err| {
            error!(
                user_id = %id,
                error = ?err,
                "failed to check super-admin assignments"
            );
            Error::InternalError(err.into())
        })?;

        if is_super_admin && count <= 1 {
            return Err(Error::CannotRemoveLastSuperAdmin);
        }

        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(|err| {
                error!(error = ?err, "failed to delete user");
                Error::InternalError(err.into())
            })?;

        if result.rows_affected() == 0 {
            return Err(Error::UserNotFound(id));
        }

        tx.commit().await.map_err(|err| {
            error!(error = ?err, "failed to commit transaction");
            Error::InternalError(err.into())
        })?;

        Ok(())
    }
}
