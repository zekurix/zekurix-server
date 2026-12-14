use async_trait::async_trait;

use crate::error::Result;
use crate::router::{Page, Pagination};
use crate::user::UserId;

use super::{Group, GroupId, GroupSummary, MemberId};

#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait GroupRepository: Send + Sync {
    async fn create_group(&self, group: Group) -> Result<Group>;
    async fn get_group(&self, id: GroupId) -> Result<Group>;
    async fn list_groups(&self, pagination: Pagination) -> Result<Page<GroupSummary>>;
    async fn delete_group(&self, id: GroupId) -> Result<()>;
    async fn add_member_to_group(&self, id: GroupId, member_id: MemberId) -> Result<()>;
    async fn remove_member_from_group(&self, id: GroupId, member_id: MemberId) -> Result<()>;
    async fn list_group_parents(&self, id: GroupId, recursive: bool) -> Result<Vec<GroupSummary>>;
    async fn list_user_groups(&self, id: UserId, recursive: bool) -> Result<Vec<GroupSummary>>;
}
