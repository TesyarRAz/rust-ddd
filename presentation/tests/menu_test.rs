use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use diesel::PgConnection;
use diesel::r2d2::ConnectionManager;
use dotenvy::dotenv;
use infrastructure::datastore::postgres::common::PgPool;
use infrastructure::datastore::postgres::menu_repo::PostgresMenuRepository;
use presentation::create_app;
use presentation::module::AppModule;
use serde_json::{Value, json};
use std::env;
use std::sync::Arc;
use tower::ServiceExt; // for `oneshot`

#[tokio::test]
async fn test_create_and_get_menu() {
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
            .with_component_parameters::<infrastructure::datastore::postgres::transaction::PostgresTransactionManager>(
                infrastructure::datastore::postgres::transaction::PostgresTransactionManagerParameters {
                    pool: pool.clone(),
                },
            )
            .build(),
    );

    let app = create_app(module);

    // 1. Create a menu
    let create_payload = json!({
        "name": "Integration Test Menu",
        "description": "Created by test",
        "price": 15000
    });

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(http::Method::POST)
                .uri("/menus")
                .header(http::header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref())
                .body(Body::from(serde_json::to_vec(&create_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);

    let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    let menu_id = body["id"].as_str().unwrap();

    // 2. Get the created menu
    let response = app
        .oneshot(
            Request::builder()
                .method(http::Method::GET)
                .uri(format!("/menus/{}", menu_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["name"], "Integration Test Menu");
}

#[tokio::test]
async fn test_update_and_delete_menu() {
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
            .with_component_parameters::<infrastructure::datastore::postgres::transaction::PostgresTransactionManager>(
                infrastructure::datastore::postgres::transaction::PostgresTransactionManagerParameters {
                    pool: pool.clone(),
                },
            )
            .build(),
    );

    let app = create_app(module);

    // 1. Create
    let create_payload = json!({
        "name": "To Be Updated",
        "description": "Old desc",
        "price": 1000
    });
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(http::Method::POST)
                .uri("/menus")
                .header(http::header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref())
                .body(Body::from(serde_json::to_vec(&create_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    let body = hyper::body::to_bytes(response.into_body()).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    let menu_id = body["id"].as_str().unwrap();

    // 2. Update
    let update_payload = json!({
        "name": "Updated Name",
        "description": "New desc",
        "price": 2000
    });
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(http::Method::PUT)
                .uri(format!("/menus/{}", menu_id))
                .header(http::header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref())
                .body(Body::from(serde_json::to_vec(&update_payload).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    // 3. Delete
    let response = app
        .oneshot(
            Request::builder()
                .method(http::Method::DELETE)
                .uri(format!("/menus/{}", menu_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
