use axum::{
    routing::{get, post, put, delete},
    Router,
};
use infrastructure::datastore::postgres::menu_repo::{PgPool, PostgresMenuRepository};
use diesel::r2d2::ConnectionManager;
use diesel::PgConnection;
use presentation::module::AppModule;
use presentation::api::menu_handler;
use std::sync::Arc;
use dotenvy::dotenv;
use std::env;
use tower_http::trace::TraceLayer;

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
            .build(),
    );

    let app = Router::new()
        .route("/menus", get(menu_handler::get_all_menus).post(menu_handler::create_menu))
        .route("/menus/:id", get(menu_handler::get_menu_by_id).put(menu_handler::update_menu).delete(menu_handler::delete_menu))
        .layer(TraceLayer::new_for_http())
        .with_state(module);

    let addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Listening on {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}
