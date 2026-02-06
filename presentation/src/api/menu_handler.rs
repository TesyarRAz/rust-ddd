use crate::module::AppModule;
use application::menu::dto::{CreateMenuDto, UpdateMenuDto};
use application::menu::service::MenuService;
use axum::{Json, extract::Path, extract::Query, http::StatusCode, response::IntoResponse};
use domain::common::pagination::{CursorRequest, PaginationRequest};
use shaku_axum::Inject;
use uuid::Uuid;

pub async fn get_all_menus(
    menu_service: Inject<AppModule, dyn MenuService>,
    Query(req): Query<PaginationRequest>,
) -> impl IntoResponse {
    match menu_service.get_all_menus_paginated(req).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn get_all_menus_cursor(
    menu_service: Inject<AppModule, dyn MenuService>,
    Query(req): Query<CursorRequest>,
) -> impl IntoResponse {
    match menu_service.get_all_menus_cursor(req).await {
        Ok(res) => (StatusCode::OK, Json(res)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn get_menu_by_id(
    menu_service: Inject<AppModule, dyn MenuService>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match menu_service.get_menu_by_id(id).await {
        Ok(Some(menu)) => (StatusCode::OK, Json(menu)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "Menu not found").into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn create_menu(
    menu_service: Inject<AppModule, dyn MenuService>,
    Json(dto): Json<CreateMenuDto>,
) -> impl IntoResponse {
    match menu_service.create_menu(dto).await {
        Ok(menu) => (StatusCode::CREATED, Json(menu)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn update_menu(
    menu_service: Inject<AppModule, dyn MenuService>,
    Path(id): Path<Uuid>,
    Json(dto): Json<UpdateMenuDto>,
) -> impl IntoResponse {
    match menu_service.update_menu(id, dto).await {
        Ok(menu) => (StatusCode::OK, Json(menu)).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

pub async fn delete_menu(
    menu_service: Inject<AppModule, dyn MenuService>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match menu_service.delete_menu(id).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}
