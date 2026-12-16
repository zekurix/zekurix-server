use std::sync::Arc;

use crate::error::Result;
use crate::router::{Page, Pagination};
use crate::user::UserId;

use super::{Group, GroupId, GroupRepository, GroupSummary, MemberId};

pub struct GroupService {
    repository: Arc<dyn GroupRepository>,
}

impl GroupService {
    pub fn new(repository: Arc<dyn GroupRepository>) -> Self {
        Self { repository }
    }

    pub async fn create_group(&self, group: Group) -> Result<Group> {
        self.repository.create_group(group).await
    }

    pub async fn get_group(&self, id: GroupId) -> Result<Group> {
        self.repository.get_group(id).await
    }

    pub async fn list_groups(&self, pagination: Pagination) -> Result<Page<GroupSummary>> {
        self.repository.list_groups(pagination).await
    }

    pub async fn delete_group(&self, id: GroupId) -> Result<()> {
        self.repository.delete_group(id).await
    }

    pub async fn add_member_to_group(&self, id: GroupId, member_id: MemberId) -> Result<()> {
        self.repository.add_member_to_group(id, member_id).await
    }

    pub async fn remove_member_from_group(&self, id: GroupId, member_id: MemberId) -> Result<()> {
        self.repository
            .remove_member_from_group(id, member_id)
            .await
    }

    pub async fn list_group_parents(
        &self,
        id: GroupId,
        recursive: bool,
    ) -> Result<Vec<GroupSummary>> {
        self.repository.list_group_parents(id, recursive).await
    }

    pub async fn list_user_groups(&self, id: UserId, recursive: bool) -> Result<Vec<GroupSummary>> {
        self.repository.list_user_groups(id, recursive).await
    }
}

#[cfg(test)]
mod tests {
    use mockall::predicate::eq;

    use crate::error::Error;
    use crate::group::MockGroupRepository;

    use super::*;

    fn service(repository: MockGroupRepository) -> GroupService {
        GroupService::new(Arc::new(repository))
    }

    #[tokio::test]
    async fn should_create_group() {
        let group = Group::default();
        let expected_id = group.id();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_create_group()
            .withf(move |group| group.id() == expected_id)
            .times(1)
            .return_once(Ok);

        let created = service(repository).create_group(group).await.unwrap();

        assert_eq!(created.id(), expected_id);
    }

    #[tokio::test]
    async fn should_propagate_create_group_error() {
        let group = Group::default();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_create_group()
            .times(1)
            .return_once(|_| Err(Error::InternalError(anyhow::anyhow!("error"))));

        let result = service(repository).create_group(group).await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_get_group() {
        let expected = Group::default();
        let id = expected.id();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_get_group()
            .with(eq(id))
            .times(1)
            .return_once(move |_| Ok(expected));

        let group = service(repository).get_group(id).await.unwrap();

        assert_eq!(group.id(), id);
    }

    #[tokio::test]
    async fn should_propagate_get_group_error() {
        let id = GroupId::new();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_get_group()
            .with(eq(id))
            .times(1)
            .return_once(move |_| Err(Error::GroupNotFound(id)));

        let result = service(repository).get_group(id).await;

        assert!(matches!(result, Err(Error::GroupNotFound(group_id)) if group_id == id));
    }

    #[tokio::test]
    async fn should_list_groups() {
        let pagination = Pagination::default();
        let expected = vec![GroupSummary::from_parts(GroupId::new())];
        let expected_ids = expected.iter().map(|group| group.id()).collect::<Vec<_>>();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_list_groups()
            .with(eq(pagination))
            .times(1)
            .return_once(move |_| Ok(Page::new(expected, pagination, 1)));

        let groups = service(repository).list_groups(pagination).await.unwrap();

        assert_eq!(
            groups
                .items
                .iter()
                .map(|group| group.id())
                .collect::<Vec<_>>(),
            expected_ids
        );
        assert_eq!(groups.pagination, pagination);
        assert_eq!(groups.total, 1);
    }

    #[tokio::test]
    async fn should_propagate_list_groups_error() {
        let pagination = Pagination::default();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_list_groups()
            .with(eq(pagination))
            .times(1)
            .return_once(|_| Err(Error::InternalError(anyhow::anyhow!("error"))));

        let result = service(repository).list_groups(pagination).await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_delete_group() {
        let id = GroupId::new();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_delete_group()
            .with(eq(id))
            .times(1)
            .return_once(|_| Ok(()));

        service(repository).delete_group(id).await.unwrap();
    }

    #[tokio::test]
    async fn should_propagate_delete_group_error() {
        let id = GroupId::new();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_delete_group()
            .with(eq(id))
            .times(1)
            .return_once(move |_| Err(Error::GroupNotFound(id)));

        let result = service(repository).delete_group(id).await;

        assert!(matches!(result, Err(Error::GroupNotFound(group_id)) if group_id == id));
    }

    #[tokio::test]
    async fn should_add_member_to_group() {
        let id = GroupId::new();
        let member_id = MemberId::User(UserId::new());

        let mut repository = MockGroupRepository::new();
        repository
            .expect_add_member_to_group()
            .with(eq(id), eq(member_id))
            .times(1)
            .return_once(|_, _| Ok(()));

        service(repository)
            .add_member_to_group(id, member_id)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn should_propagate_add_member_to_group_error() {
        let id = GroupId::new();
        let member_id = MemberId::User(UserId::new());

        let mut repository = MockGroupRepository::new();
        repository
            .expect_add_member_to_group()
            .with(eq(id), eq(member_id))
            .times(1)
            .return_once(move |_, _| Err(Error::DuplicateMember(member_id)));

        let result = service(repository).add_member_to_group(id, member_id).await;

        assert!(matches!(
            result,
            Err(Error::DuplicateMember(duplicate_id)) if duplicate_id == member_id
        ));
    }

    #[tokio::test]
    async fn should_remove_member_from_group() {
        let id = GroupId::new();
        let member_id = MemberId::User(UserId::new());

        let mut repository = MockGroupRepository::new();
        repository
            .expect_remove_member_from_group()
            .with(eq(id), eq(member_id))
            .times(1)
            .return_once(|_, _| Ok(()));

        service(repository)
            .remove_member_from_group(id, member_id)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn should_propagate_remove_member_from_group_error() {
        let id = GroupId::new();
        let member_id = MemberId::User(UserId::new());

        let mut repository = MockGroupRepository::new();
        repository
            .expect_remove_member_from_group()
            .with(eq(id), eq(member_id))
            .times(1)
            .return_once(move |_, _| Err(Error::GroupNotFound(id)));

        let result = service(repository)
            .remove_member_from_group(id, member_id)
            .await;

        assert!(matches!(result, Err(Error::GroupNotFound(group_id)) if group_id == id));
    }

    #[tokio::test]
    async fn should_list_group_parents() {
        let id = GroupId::new();
        let recursive = true;
        let expected = vec![GroupSummary::from_parts(GroupId::new())];
        let expected_ids = expected.iter().map(|group| group.id()).collect::<Vec<_>>();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_list_group_parents()
            .with(eq(id), eq(recursive))
            .times(1)
            .return_once(move |_, _| Ok(expected));

        let groups = service(repository)
            .list_group_parents(id, recursive)
            .await
            .unwrap();

        assert_eq!(
            groups.iter().map(|group| group.id()).collect::<Vec<_>>(),
            expected_ids
        );
    }

    #[tokio::test]
    async fn should_propagate_list_group_parents_error() {
        let id = GroupId::new();
        let recursive = false;

        let mut repository = MockGroupRepository::new();
        repository
            .expect_list_group_parents()
            .with(eq(id), eq(recursive))
            .times(1)
            .return_once(move |_, _| Err(Error::GroupNotFound(id)));

        let result = service(repository).list_group_parents(id, recursive).await;

        assert!(matches!(result, Err(Error::GroupNotFound(group_id)) if group_id == id));
    }

    #[tokio::test]
    async fn should_list_user_groups() {
        let id = UserId::new();
        let recursive = true;
        let expected = vec![GroupSummary::from_parts(GroupId::new())];
        let expected_ids = expected.iter().map(|group| group.id()).collect::<Vec<_>>();

        let mut repository = MockGroupRepository::new();
        repository
            .expect_list_user_groups()
            .with(eq(id), eq(recursive))
            .times(1)
            .return_once(move |_, _| Ok(expected));

        let groups = service(repository)
            .list_user_groups(id, recursive)
            .await
            .unwrap();

        assert_eq!(
            groups.iter().map(|group| group.id()).collect::<Vec<_>>(),
            expected_ids
        );
    }

    #[tokio::test]
    async fn should_propagate_list_user_groups_error() {
        let id = UserId::new();
        let recursive = false;

        let mut repository = MockGroupRepository::new();
        repository
            .expect_list_user_groups()
            .with(eq(id), eq(recursive))
            .times(1)
            .return_once(move |_, _| Err(Error::UserNotFound(id)));

        let result = service(repository).list_user_groups(id, recursive).await;

        assert!(matches!(result, Err(Error::UserNotFound(user_id)) if user_id == id));
    }
}
