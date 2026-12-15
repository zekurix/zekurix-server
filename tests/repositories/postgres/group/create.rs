use zekurix_server::error::Error;
use zekurix_server::group::{Group, GroupRepository, MemberId};
use zekurix_server::user::UserId;

use super::harness::TestHarness;

#[tokio::test]
async fn should_create_empty_group() {
    // Create an empty group and verify that it is persisted.
    let harness = TestHarness::new().await;
    let group = Group::default();

    let created = harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();

    assert_eq!(created, group);

    let persisted = harness.repository.get_group(group.id()).await.unwrap();
    assert_eq!(persisted, group);

    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM groups WHERE id = $1")
        .bind(group.id())
        .fetch_one(&harness.pool)
        .await
        .unwrap();

    assert_eq!(count, 1);
}

#[tokio::test]
async fn should_reject_duplicate_group_id() {
    // Attempt to create two groups with the same ID.
    // Verify that the second creation fails without modifying the existing group.
    let harness = TestHarness::new().await;
    let group = Group::default();

    harness
        .repository
        .create_group(group.clone())
        .await
        .unwrap();

    let result = harness.repository.create_group(group.clone()).await;

    assert!(matches!(result, Err(Error::InternalError(_))));

    let persisted = harness.repository.get_group(group.id()).await.unwrap();
    assert_eq!(persisted, group);
}

#[tokio::test]
async fn should_preserve_uniqueness_under_concurrent_creation() {
    // Create the same group concurrently.
    // Verify that exactly one creation succeeds.
    let harness = TestHarness::new().await;
    let group = Group::default();

    let first = harness.repository.create_group(group.clone());
    let second = harness.repository.create_group(group.clone());

    let (first_result, second_result) = tokio::join!(first, second);

    assert!(matches!(
        (&first_result, &second_result),
        (Ok(_), Err(Error::InternalError(_))) | (Err(Error::InternalError(_)), Ok(_))
    ));

    let count = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM groups WHERE id = $1")
        .bind(group.id())
        .fetch_one(&harness.pool)
        .await
        .unwrap();

    assert_eq!(count, 1);
}

#[tokio::test]
async fn should_reject_group_creation_with_members() {
    // Attempt to create a group containing members.
    // Verify that creation is rejected rather than silently ignoring members.
    let harness = TestHarness::new().await;
    let member = MemberId::User(UserId::new());
    let group = Group::new(vec![member]);

    let result = harness.repository.create_group(group.clone()).await;

    assert!(matches!(result, Err(Error::InternalError(_))));

    let exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS (SELECT 1 FROM groups WHERE id = $1)")
            .bind(group.id())
            .fetch_one(&harness.pool)
            .await
            .unwrap();

    assert!(!exists);
}
