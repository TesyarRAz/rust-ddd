use diesel::PgConnection;
use diesel::r2d2::ConnectionManager;
use domain::common::{TransactionCallback, TransactionContext, TransactionManager};
use domain::menu::entity::Menu;
use domain::menu::repository::MenuRepository;
use dotenvy::dotenv;
use futures::FutureExt;
use futures::future::BoxFuture;
use infrastructure::datastore::postgres::common::PgPool;
use infrastructure::datastore::postgres::menu_repo::PostgresMenuRepository;
use infrastructure::datastore::postgres::transaction::PostgresTransactionManager;
use presentation::module::AppModule;
use shaku::HasComponent;
use std::env;
use std::sync::Arc;
use uuid::Uuid;

struct CreateTwoMenusCallback {
    repo: Arc<dyn MenuRepository>,
    id1: Uuid,
    id2: Uuid,
}

impl TransactionCallback for CreateTwoMenusCallback {
    fn run<'a>(
        self: Box<Self>,
        ctx: &'a mut TransactionContext,
    ) -> BoxFuture<'a, anyhow::Result<()>> {
        async move {
            let menu1 = Menu {
                id: self.id1,
                name: "Tx Menu 1".to_string(),
                description: None,
                price: 100,
            };

            let menu2 = Menu {
                id: self.id2,
                name: "Tx Menu 2".to_string(),
                description: None,
                price: 200,
            };

            self.repo.create(Some(&mut *ctx), menu1).await?;
            self.repo.create(Some(&mut *ctx), menu2).await?;

            Ok(())
        }
        .boxed()
    }
}

struct CreateAndFailCallback {
    repo: Arc<dyn MenuRepository>,
    id: Uuid,
}

impl TransactionCallback for CreateAndFailCallback {
    fn run<'a>(
        self: Box<Self>,
        ctx: &'a mut TransactionContext,
    ) -> BoxFuture<'a, anyhow::Result<()>> {
        async move {
            let menu3 = Menu {
                id: self.id,
                name: "Tx Menu 3".to_string(),
                description: None,
                price: 300,
            };

            self.repo.create(Some(ctx), menu3).await?;

            // Force error
            Err(anyhow::anyhow!("Force Rollback"))
        }
        .boxed()
    }
}

#[tokio::test]
async fn test_transaction_rollback() {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = Arc::new(
        PgPool::builder()
            .build(manager)
            .expect("Failed to create pool"),
    );

    let module = Arc::new(
        AppModule::builder()
            .with_component_parameters::<PostgresMenuRepository>(
                infrastructure::datastore::postgres::menu_repo::PostgresMenuRepositoryParameters {
                    pool: pool.clone(),
                },
            )
            .with_component_parameters::<PostgresTransactionManager>(
                infrastructure::datastore::postgres::transaction::PostgresTransactionManagerParameters {
                    pool: pool.clone(),
                },
            )
            .build(),
    );

    let transaction_manager: Arc<dyn TransactionManager> = module.resolve();
    let menu_repo: Arc<dyn MenuRepository> = module.resolve();

    // 1. Successful Transaction
    let menu1_id = Uuid::new_v4();
    let menu2_id = Uuid::new_v4();

    let result = transaction_manager
        .execute(Box::new(CreateTwoMenusCallback {
            repo: menu_repo.clone(),
            id1: menu1_id,
            id2: menu2_id,
        }))
        .await;

    assert!(result.is_ok());

    // Verify they exist (outside transaction)
    let m1 = menu_repo.find_by_id(None, menu1_id).await.unwrap();
    let m2 = menu_repo.find_by_id(None, menu2_id).await.unwrap();
    assert!(m1.is_some());
    assert!(m2.is_some());

    // 2. Failed Transaction (Rollback)
    let menu3_id = Uuid::new_v4();

    let result = transaction_manager
        .execute(Box::new(CreateAndFailCallback {
            repo: menu_repo.clone(),
            id: menu3_id,
        }))
        .await;

    assert!(result.is_err());

    // Verify menu3 does NOT exist
    let m3 = menu_repo.find_by_id(None, menu3_id).await.unwrap();
    assert!(m3.is_none());
}
