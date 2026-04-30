use axum::{
    routing::{get, post, put, delete},
    Router,
};
use sqlx::PgPool;

use crate::handlers;

pub fn job_routes() -> Router<PgPool> {
    Router::new()
        .route("/", get(handlers::list_jobs))
        .route("/", post(handlers::create_job))
        .route("/:id", get(handlers::get_job))
        .route("/:id", put(handlers::update_job))
        .route("/:id", delete(handlers::delete_job))
}