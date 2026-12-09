use async_trait::async_trait;

use crate::authorization::RoleId;
use crate::error::Result;
use crate::identity::Identity;
use crate::router::{Page, Pagination};

use super::{User, UserId};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: User, identity: Identity) -> Result<User>;
    async fn find(&self, id: UserId) -> Result<User>;
    async fn list(&self, pagination: Pagination) -> Result<Page<User>>;
    async fn delete(&self, id: UserId, super_admin_role_id: RoleId) -> Result<()>;
}
