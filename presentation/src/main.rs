use diesel::PgConnection;
use diesel::r2d2::ConnectionManager;
use dotenvy::dotenv;
use infrastructure::datastore::postgres::common::PgPool;
use infrastructure::datastore::postgres::menu_repo::PostgresMenuRepository;
use presentation::create_app;
use presentation::module::AppModule;
use std::env;
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = Arc::new(PgPool::builder().build(manager)?);

    let module = Arc::new(
        AppModule::builder()
            .with_component_parameters::<PostgresMenuRepository>(
                infrastructure::datastore::postgres::menu_repo::PostgresMenuRepositoryParameters {
                    pool: pool.clone(),
                },
            )
            .with_component_parameters::<infrastructure::datastore::postgres::transaction::PostgresTransactionManager>(
                infrastructure::datastore::postgres::transaction::PostgresTransactionManagerParameters {
                    pool: pool.clone(),
                },
            )
            .build(),
    );

    let app = create_app(module);

    let addr = "0.0.0.0:3000";
    println!("Listening on {}", addr);
    axum::Server::bind(&addr.parse().unwrap())
        .serve(app.into_make_service())
        .await?;

    Ok(())
}
