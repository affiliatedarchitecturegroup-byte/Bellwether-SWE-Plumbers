use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::PgPool;

use crate::handlers;

pub fn inventory_routes() -> Router<PgPool> {
    Router::new()
        .route("/", get(handlers::list_inventory))
        .route("/", post(handlers::create_inventory))
        .route("/:id", get(handlers::get_inventory))
        .route("/:id", put(handlers::update_inventory))
        .route("/:id", delete(handlers::delete_inventory))
        .route("/sku/:sku", get(handlers::get_inventory_by_sku))
        .route("/movements", post(handlers::create_stock_movement))
        .route("/movements/:sku", get(handlers::get_stock_movements))
}