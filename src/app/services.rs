use std::sync::Arc;

use async_trait::async_trait;

use crate::authorization::{AuthorizationBootstrapService, AuthorizationService};
use crate::error::Result;
use crate::group::GroupService;
use crate::health::{HealthCheck, HealthStatus};
use crate::identity::{AuthenticationService, JwksService};
use crate::openapi::OpenApiService;
use crate::settings::Settings;
use crate::user::UserService;

use super::repositories::Repositories;
use super::stores::Stores;

pub struct Services {
    pub openapi: OpenApiService,
    pub jwks: Arc<JwksService>,
    pub authentication: AuthenticationService,
    pub user: UserService,
    pub authorization: AuthorizationService,
    pub group: GroupService,
}

impl Services {
    pub async fn new(
        settings: &Settings,
        repositories: &Repositories,
        stores: &Stores,
    ) -> Result<Self> {
        let openapi = OpenApiService::new(&settings.authentication)?;

        let jwks = JwksService::start(
            &settings.authentication.provider,
            stores.verification_key.clone(),
        )
        .await?;

        let authentication = AuthenticationService::new(
            &settings.authentication,
            stores.verification_key.clone(),
            repositories.identity.clone(),
            repositories.user.clone(),
        );

        let authorization_bootstrap = AuthorizationBootstrapService::new(
            &settings.authorization.bootstrap,
            repositories.authorization_bootstrap.clone(),
            repositories.authorization.clone(),
        );
        authorization_bootstrap.bootstrap().await?;
        let builtin_roles = authorization_bootstrap.builtin_roles().await?;

        let user = UserService::new(
            &settings.authentication,
            repositories.user.clone(),
            builtin_roles.super_admin.id(),
        )?;

        let authorization =
            AuthorizationService::new(repositories.authorization.clone(), builtin_roles)?;

        let group = GroupService::new(repositories.group.clone());

        Ok(Self {
            openapi,
            jwks,
            authentication,
            user,
            authorization,
            group,
        })
    }
}

#[async_trait]
impl HealthCheck for Services {
    async fn health(&self) -> HealthStatus {
        self.jwks.health().await
    }
}
