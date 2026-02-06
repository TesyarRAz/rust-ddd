pub mod api;
pub mod module;

use crate::api::menu_handler;
use crate::module::AppModule;
use axum::{Router, routing::get};
use std::sync::Arc;
use tower_http::trace::TraceLayer;

pub fn create_app(module: Arc<AppModule>) -> Router {
    Router::new()
        .route(
            "/menus",
            get(menu_handler::get_all_menus).post(menu_handler::create_menu),
        )
        .route("/menus/cursor", get(menu_handler::get_all_menus_cursor))
        .route(
            "/menus/:id",
            get(menu_handler::get_menu_by_id)
                .put(menu_handler::update_menu)
                .delete(menu_handler::delete_menu),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(module)
}
