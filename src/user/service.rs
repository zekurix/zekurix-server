use std::sync::Arc;

use crate::authorization::RoleId;
use crate::error::{Error, Result};
use crate::identity::{Identity, Issuer, Subject};
use crate::router::{Page, Pagination};
use crate::settings::AuthenticationSettings;

use super::{User, UserId, UserRepository};

pub struct UserService {
    allowed_issuers: Vec<Issuer>,
    repository: Arc<dyn UserRepository>,
    super_admin_role_id: RoleId,
}

impl UserService {
    pub fn new(
        settings: &AuthenticationSettings,
        repository: Arc<dyn UserRepository>,
        super_admin_role_id: RoleId,
    ) -> Result<Self> {
        let allowed_issuers = settings
            .issuers
            .iter()
            .map(|issuer| Issuer::new(issuer))
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            allowed_issuers,
            repository,
            super_admin_role_id,
        })
    }

    pub async fn create(&self, issuer: Issuer, subject: Subject) -> Result<User> {
        if !self.allowed_issuers.contains(&issuer) {
            return Err(Error::InvalidIssuer(issuer.to_string()));
        }

        let user = User::new();
        let identity = Identity::new(issuer, subject, user.id);
        self.repository.create(user, identity).await
    }

    pub async fn find(&self, id: UserId) -> Result<User> {
        self.repository.find(id).await
    }

    pub async fn list(&self, pagination: Pagination) -> Result<Page<User>> {
        self.repository.list(pagination).await
    }

    pub async fn delete(&self, id: UserId) -> Result<()> {
        self.repository.delete(id, self.super_admin_role_id).await
    }
}

#[cfg(test)]
mod tests {
    use mockall::predicate::eq;

    use crate::user::MockUserRepository;

    use super::*;

    const ISSUER1: &str = "https://auth.example.com/my-issuer1";
    const ISSUER2: &str = "https://auth.example.com/my-issuer2";
    const SUBJECT: &str = "Alice";

    fn service_with_issuers(repository: MockUserRepository, issuers: &[&str]) -> UserService {
        let settings = AuthenticationSettings {
            issuers: issuers.iter().map(|issuer| issuer.to_string()).collect(),
            ..Default::default()
        };

        UserService::new(&settings, Arc::new(repository), RoleId::new()).unwrap()
    }

    fn service(repository: MockUserRepository) -> UserService {
        service_with_issuers(repository, &[ISSUER1])
    }

    #[tokio::test]
    async fn should_create_user_for_allowed_issuer() {
        let issuer = Issuer::new(ISSUER1).unwrap();
        let subject = Subject::new(SUBJECT).unwrap();
        let expected_issuer = issuer.clone();
        let expected_subject = subject.clone();
        let mut repository = MockUserRepository::new();
        repository
            .expect_create()
            .withf(move |user, identity| {
                identity.issuer == expected_issuer
                    && identity.subject == expected_subject
                    && identity.user_id == user.id
            })
            .times(1)
            .return_once(|user, _| Ok(user));

        let user = service(repository).create(issuer, subject).await.unwrap();

        assert_ne!(user.id, UserId::nil());
    }

    #[tokio::test]
    async fn should_create_user_for_second_allowed_issuer() {
        let issuer = Issuer::new(ISSUER2).unwrap();
        let subject = Subject::new(SUBJECT).unwrap();
        let expected_issuer = issuer.clone();
        let expected_subject = subject.clone();

        let mut repository = MockUserRepository::new();
        repository
            .expect_create()
            .withf(move |user, identity| {
                identity.issuer == expected_issuer
                    && identity.subject == expected_subject
                    && identity.user_id == user.id
            })
            .times(1)
            .return_once(|user, _| Ok(user));

        let user = service_with_issuers(repository, &[ISSUER1, ISSUER2])
            .create(issuer, subject)
            .await
            .unwrap();

        assert_ne!(user.id, UserId::nil());
    }

    #[tokio::test]
    async fn should_reject_user_creation_for_disallowed_issuer() {
        let rejected_issuer = Issuer::new("https://auth.example.com/invalid").unwrap();
        let mut repository = MockUserRepository::new();
        repository.expect_create().times(0);

        let result = service(repository)
            .create(rejected_issuer.clone(), Subject::new(SUBJECT).unwrap())
            .await;

        assert!(
            matches!(result, Err(Error::InvalidIssuer(value)) if value == rejected_issuer.to_string())
        );
    }

    #[tokio::test]
    async fn should_propagate_create_error() {
        let issuer = Issuer::new(ISSUER1).unwrap();
        let subject = Subject::new(SUBJECT).unwrap();
        let mut repository = MockUserRepository::new();
        repository
            .expect_create()
            .times(1)
            .return_once(|_, _| Err(Error::InvalidToken));

        let result = service(repository).create(issuer, subject).await;

        assert!(matches!(result, Err(Error::InvalidToken)));
    }

    #[tokio::test]
    async fn should_return_user_found_by_repository() {
        let expected_user = User::new();
        let expected_id = expected_user.id;
        let mut repository = MockUserRepository::new();
        repository
            .expect_find()
            .with(eq(expected_id))
            .times(1)
            .return_once(move |_| Ok(expected_user));

        let user = service(repository).find(expected_id).await.unwrap();

        assert_eq!(user.id, expected_id);
    }

    #[tokio::test]
    async fn should_propagate_find_error() {
        let id = UserId::new();
        let mut repository = MockUserRepository::new();
        repository
            .expect_find()
            .with(eq(id))
            .times(1)
            .return_once(move |_| Err(Error::UserNotFound(id)));

        let result = service(repository).find(id).await;

        assert!(matches!(result, Err(Error::UserNotFound(user_id)) if user_id == id));
    }

    #[tokio::test]
    async fn should_list_users() {
        let pagination = Pagination::default();
        let expected_users = vec![User::new(), User::new()];
        let expected_ids = expected_users
            .iter()
            .map(|user| user.id)
            .collect::<Vec<_>>();

        let mut repository = MockUserRepository::new();
        repository
            .expect_list()
            .with(eq(pagination))
            .times(1)
            .return_once(move |_| Ok(Page::new(expected_users, pagination, 2)));

        let users = service(repository).list(pagination).await.unwrap();

        assert_eq!(
            users.items.iter().map(|user| user.id).collect::<Vec<_>>(),
            expected_ids
        );
        assert_eq!(users.pagination, pagination);
        assert_eq!(users.total, 2);
    }

    #[tokio::test]
    async fn should_propagate_list_error() {
        let pagination = Pagination::default();

        let mut repository = MockUserRepository::new();
        repository
            .expect_list()
            .with(eq(pagination))
            .times(1)
            .return_once(|_| Err(Error::InternalError(anyhow::anyhow!("error"))));

        let result = service(repository).list(pagination).await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_delete_user() {
        let id = UserId::new();
        let super_admin_role_id = RoleId::new();

        let mut repository = MockUserRepository::new();
        repository
            .expect_delete()
            .with(eq(id), eq(super_admin_role_id))
            .times(1)
            .return_once(|_, _| Ok(()));

        let settings = AuthenticationSettings {
            issuers: vec![ISSUER1.to_string()],
            ..Default::default()
        };

        let service =
            UserService::new(&settings, Arc::new(repository), super_admin_role_id).unwrap();

        let result = service.delete(id).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn should_propagate_delete_error() {
        let id = UserId::new();
        let mut repository = MockUserRepository::new();
        repository
            .expect_delete()
            .with(eq(id), mockall::predicate::always())
            .times(1)
            .return_once(move |_, _| Err(Error::UserNotFound(id)));

        let result = service(repository).delete(id).await;

        assert!(matches!(result, Err(Error::UserNotFound(user_id)) if user_id == id));
    }
}
