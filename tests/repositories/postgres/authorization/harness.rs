use sqlx::PgPool;

use zekurix_server::authorization::{
    AuthorizationRepository, PostgresAuthorizationRepository, RoleId, RoleName,
};
use zekurix_server::user::PostgresUserRepository;

use crate::repositories::postgres::test_database::TestDatabase;

pub(super) struct TestHarness {
    _database: TestDatabase,
    pub(super) pool: PgPool,
    pub(super) repository: PostgresAuthorizationRepository,
    pub(super) user_repository: PostgresUserRepository,
    pub(super) super_admin_role_id: RoleId,
}

impl TestHarness {
    pub(super) async fn new() -> Self {
        let database = TestDatabase::new().await;
        let pool = database.pool.clone();

        let repository = PostgresAuthorizationRepository::new(pool.clone());
        let user_repository = PostgresUserRepository::new(pool.clone());

        let super_admin_role_id = repository
            .get_role_by_name(&RoleName::new("super-admin").unwrap())
            .await
            .unwrap()
            .id();

        Self {
            _database: database,
            pool,
            repository,
            user_repository,
            super_admin_role_id,
        }
    }
}
