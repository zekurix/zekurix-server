use std::sync::Arc;

use tracing::info;

use crate::authorization::{AuthorizationRepository, RoleName};
use crate::error::{Error, Result};
use crate::identity::{Identity, Issuer, Subject};
use crate::settings::BootstrapSettings;
use crate::user::User;

use super::BuiltinRoles;
use super::repository::{AuthorizationBootstrapRepository, AuthorizationBootstrapTransaction};

const BOOTSTRAP_NAME: &str = "authorization";
const SUPER_ADMIN_ROLE_NAME: &str = "super-admin";
const ANYONE_ROLE_NAME: &str = "anyone";

pub struct AuthorizationBootstrapService {
    settings: BootstrapSettings,
    repository: Arc<dyn AuthorizationBootstrapRepository>,
    authorization_repository: Arc<dyn AuthorizationRepository>,
}

impl AuthorizationBootstrapService {
    pub fn new(
        settings: &BootstrapSettings,
        repository: Arc<dyn AuthorizationBootstrapRepository>,
        authorization_repository: Arc<dyn AuthorizationRepository>,
    ) -> Self {
        Self {
            settings: settings.clone(),
            repository,
            authorization_repository,
        }
    }

    pub async fn bootstrap(&self) -> Result<()> {
        let mut tx = self.repository.begin().await?;

        // The bootstrap was already completed by this or another instance.
        if tx.is_completed(BOOTSTRAP_NAME).await? {
            info!("authorization bootstrap already completed, skipping");
            return Ok(());
        }

        self.create_super_admin(&mut *tx).await?;
        self.configure_anyone(&mut *tx).await?;

        tx.mark_completed(BOOTSTRAP_NAME).await?;
        tx.commit().await?;

        Ok(())
    }

    pub async fn builtin_roles(&self) -> Result<BuiltinRoles> {
        let super_admin = self
            .authorization_repository
            .get_role_by_name(&RoleName::new(SUPER_ADMIN_ROLE_NAME)?)
            .await?;

        let anyone = self
            .authorization_repository
            .get_role_by_name(&RoleName::new(ANYONE_ROLE_NAME)?)
            .await?;

        Ok(BuiltinRoles {
            super_admin: super_admin.id(),
            anyone: anyone.id(),
        })
    }

    fn build_super_admin(&self) -> Result<(User, Identity, RoleName)> {
        let super_admin =
            self.settings
                .super_admin
                .as_ref()
                .ok_or_else(|| Error::InvalidSettings {
                    setting: "authorization.bootstrap.super_admin".into(),
                    reason: "must be configured for the initial authorization bootstrap".into(),
                })?;

        let user = User::new();

        let identity = Identity::new(
            Issuer::new(&super_admin.issuer)?,
            Subject::new(&super_admin.subject)?,
            user.id,
        );

        let role_name = RoleName::new(SUPER_ADMIN_ROLE_NAME)?;

        Ok((user, identity, role_name))
    }

    async fn create_super_admin(
        &self,
        tx: &mut dyn AuthorizationBootstrapTransaction,
    ) -> Result<()> {
        // A super-admin must be configured for the initial bootstrap.
        let (user, identity, role_name) = self.build_super_admin()?;

        tx.create_super_admin(user, identity, role_name).await
    }

    async fn configure_anyone(&self, tx: &mut dyn AuthorizationBootstrapTransaction) -> Result<()> {
        let Some(anyone) = &self.settings.anyone else {
            info!("skipping anyone role configuration: no configuration provided");
            return Ok(());
        };

        let role_name = RoleName::new(ANYONE_ROLE_NAME)?;

        tx.configure_role(role_name, &anyone.permissions).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::authorization::bootstrap::{
        MockAuthorizationBootstrapRepository, MockAuthorizationBootstrapTransaction,
    };
    use crate::authorization::{MockAuthorizationRepository, Role};
    use crate::settings::{AnyoneSettings, SuperAdminSettings};

    fn settings(
        super_admin: Option<SuperAdminSettings>,
        anyone: Option<AnyoneSettings>,
    ) -> BootstrapSettings {
        BootstrapSettings {
            super_admin,
            anyone,
        }
    }

    fn valid_super_admin() -> SuperAdminSettings {
        SuperAdminSettings {
            issuer: "https://auth.example.com/my-issuer".into(),
            subject: "admin".into(),
        }
    }

    fn valid_settings() -> BootstrapSettings {
        settings(Some(valid_super_admin()), None)
    }

    fn valid_settings_with_anyone() -> BootstrapSettings {
        settings(
            Some(valid_super_admin()),
            Some(AnyoneSettings {
                permissions: Vec::new(),
            }),
        )
    }

    fn repository_with_transaction(
        transaction: MockAuthorizationBootstrapTransaction,
    ) -> MockAuthorizationBootstrapRepository {
        let mut repository = MockAuthorizationBootstrapRepository::new();

        repository.expect_begin().times(1).return_once(move || {
            Ok(Box::new(transaction) as Box<dyn AuthorizationBootstrapTransaction>)
        });

        repository
    }

    fn service(
        settings: BootstrapSettings,
        repository: MockAuthorizationBootstrapRepository,
    ) -> AuthorizationBootstrapService {
        AuthorizationBootstrapService::new(
            &settings,
            Arc::new(repository),
            Arc::new(MockAuthorizationRepository::new()),
        )
    }

    fn service_with_authorization_repository(
        authorization_repository: MockAuthorizationRepository,
    ) -> AuthorizationBootstrapService {
        AuthorizationBootstrapService::new(
            &valid_settings(),
            Arc::new(MockAuthorizationBootstrapRepository::new()),
            Arc::new(authorization_repository),
        )
    }

    #[test]
    fn should_create_super_admin() {
        let service = service(
            valid_settings(),
            MockAuthorizationBootstrapRepository::new(),
        );

        let (user, identity, role_name) = service.build_super_admin().unwrap();

        assert_eq!(
            identity.issuer.as_str(),
            "https://auth.example.com/my-issuer"
        );
        assert_eq!(identity.subject.as_str(), "admin");
        assert_eq!(identity.user_id, user.id);
        assert_eq!(role_name.as_str(), SUPER_ADMIN_ROLE_NAME);
    }

    #[test]
    fn should_reject_missing_super_admin() {
        let service = service(
            settings(None, None),
            MockAuthorizationBootstrapRepository::new(),
        );

        let result = service.build_super_admin();

        assert!(matches!(
            result,
            Err(Error::InvalidSettings { setting, .. }) if setting == "authorization.bootstrap.super_admin"
        ));
    }

    #[test]
    fn should_reject_invalid_super_admin_issuer() {
        let service = service(
            settings(
                Some(SuperAdminSettings {
                    issuer: String::new(),
                    subject: "admin".into(),
                }),
                None,
            ),
            MockAuthorizationBootstrapRepository::new(),
        );

        let result = service.build_super_admin();

        assert!(matches!(result, Err(Error::InvalidIssuer(_))));
    }

    #[test]
    fn should_reject_invalid_super_admin_subject() {
        let service = service(
            settings(
                Some(SuperAdminSettings {
                    issuer: "https://auth.example.com/my-issuer".into(),
                    subject: String::new(),
                }),
                None,
            ),
            MockAuthorizationBootstrapRepository::new(),
        );

        let result = service.build_super_admin();

        assert!(matches!(result, Err(Error::InvalidSubject(_))));
    }

    #[tokio::test]
    async fn should_skip_bootstrap_when_already_completed() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(true));

        let repository = repository_with_transaction(transaction);

        let result = service(settings(None, None), repository).bootstrap().await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn should_propagate_begin_error() {
        let mut repository = MockAuthorizationBootstrapRepository::new();
        repository
            .expect_begin()
            .times(1)
            .return_once(|| Err(Error::InternalError(anyhow::anyhow!("begin failed"))));

        let result = service(valid_settings(), repository).bootstrap().await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_propagate_is_completed_error() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Err(Error::InternalError(anyhow::anyhow!("check failed"))));

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings(), repository).bootstrap().await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_propagate_create_super_admin_error() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(false));
        transaction
            .expect_create_super_admin()
            .times(1)
            .return_once(|_, _, _| Err(Error::InternalError(anyhow::anyhow!("create failed"))));

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings(), repository).bootstrap().await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_skip_anyone_configuration_when_not_configured() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(false));
        transaction
            .expect_create_super_admin()
            .times(1)
            .return_once(|_, _, _| Ok(()));
        transaction
            .expect_mark_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(()));
        transaction.expect_commit().times(1).return_once(|| Ok(()));

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings(), repository).bootstrap().await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn should_configure_anyone_when_configured() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(false));
        transaction
            .expect_create_super_admin()
            .times(1)
            .return_once(|_, _, _| Ok(()));
        transaction
            .expect_configure_role()
            .withf(|role_name, permissions| {
                role_name.as_str() == ANYONE_ROLE_NAME && permissions.is_empty()
            })
            .times(1)
            .return_once(|_, _| Ok(()));
        transaction
            .expect_mark_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(()));
        transaction.expect_commit().times(1).return_once(|| Ok(()));

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings_with_anyone(), repository)
            .bootstrap()
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn should_propagate_configure_anyone_error() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(false));
        transaction
            .expect_create_super_admin()
            .times(1)
            .return_once(|_, _, _| Ok(()));
        transaction
            .expect_configure_role()
            .withf(|role_name, permissions| {
                role_name.as_str() == ANYONE_ROLE_NAME && permissions.is_empty()
            })
            .times(1)
            .return_once(|_, _| {
                Err(Error::InternalError(anyhow::anyhow!(
                    "configure anyone failed"
                )))
            });

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings_with_anyone(), repository)
            .bootstrap()
            .await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_propagate_mark_completed_error() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(false));
        transaction
            .expect_create_super_admin()
            .times(1)
            .return_once(|_, _, _| Ok(()));
        transaction
            .expect_mark_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Err(Error::InternalError(anyhow::anyhow!("mark failed"))));

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings(), repository).bootstrap().await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_propagate_commit_error() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(false));
        transaction
            .expect_create_super_admin()
            .times(1)
            .return_once(|_, _, _| Ok(()));
        transaction
            .expect_mark_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(()));
        transaction
            .expect_commit()
            .times(1)
            .return_once(|| Err(Error::InternalError(anyhow::anyhow!("commit failed"))));

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings(), repository).bootstrap().await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_complete_bootstrap_successfully() {
        let mut transaction = MockAuthorizationBootstrapTransaction::new();
        transaction
            .expect_is_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(false));
        transaction
            .expect_create_super_admin()
            .withf(|user, identity, role_name| {
                identity.issuer.as_str() == "https://auth.example.com/my-issuer"
                    && identity.subject.as_str() == "admin"
                    && identity.user_id == user.id
                    && role_name.as_str() == SUPER_ADMIN_ROLE_NAME
            })
            .times(1)
            .return_once(|_, _, _| Ok(()));
        transaction
            .expect_mark_completed()
            .withf(|name| name == BOOTSTRAP_NAME)
            .times(1)
            .return_once(|_| Ok(()));
        transaction.expect_commit().times(1).return_once(|| Ok(()));

        let repository = repository_with_transaction(transaction);

        let result = service(valid_settings(), repository).bootstrap().await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn should_get_builtin_roles() {
        let mut repository = MockAuthorizationRepository::new();

        let super_admin = Role::new(RoleName::new(SUPER_ADMIN_ROLE_NAME).unwrap(), vec![]);
        let anyone = Role::new(RoleName::new(ANYONE_ROLE_NAME).unwrap(), vec![]);

        let super_admin_id = super_admin.id();
        let anyone_id = anyone.id();

        repository
            .expect_get_role_by_name()
            .withf(|name| name.as_str() == SUPER_ADMIN_ROLE_NAME)
            .times(1)
            .return_once(move |_| Ok(super_admin));

        repository
            .expect_get_role_by_name()
            .withf(|name| name.as_str() == ANYONE_ROLE_NAME)
            .times(1)
            .return_once(move |_| Ok(anyone));

        let service = service_with_authorization_repository(repository);

        let roles = service.builtin_roles().await.unwrap();

        assert_eq!(roles.super_admin, super_admin_id);
        assert_eq!(roles.anyone, anyone_id);
    }

    #[tokio::test]
    async fn should_propagate_super_admin_lookup_error() {
        let mut repository = MockAuthorizationRepository::new();

        repository
            .expect_get_role_by_name()
            .withf(|name| name.as_str() == SUPER_ADMIN_ROLE_NAME)
            .times(1)
            .return_once(|_| {
                Err(Error::InternalError(anyhow::anyhow!(
                    "super-admin lookup failed"
                )))
            });

        let service = service_with_authorization_repository(repository);

        let result = service.builtin_roles().await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }

    #[tokio::test]
    async fn should_propagate_anyone_lookup_error() {
        let mut repository = MockAuthorizationRepository::new();

        let super_admin = Role::new(RoleName::new(SUPER_ADMIN_ROLE_NAME).unwrap(), vec![]);

        repository
            .expect_get_role_by_name()
            .withf(|name| name.as_str() == SUPER_ADMIN_ROLE_NAME)
            .times(1)
            .return_once(move |_| Ok(super_admin));

        repository
            .expect_get_role_by_name()
            .withf(|name| name.as_str() == ANYONE_ROLE_NAME)
            .times(1)
            .return_once(|_| {
                Err(Error::InternalError(anyhow::anyhow!(
                    "anyone lookup failed"
                )))
            });

        let service = service_with_authorization_repository(repository);

        let result = service.builtin_roles().await;

        assert!(matches!(result, Err(Error::InternalError(_))));
    }
}
