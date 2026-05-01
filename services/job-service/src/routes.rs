use axum::{
    routing::{get, post, put, delete},
    Router,
};

use crate::handlers;
use crate::services::JobService;

pub fn job_routes() -> Router<JobService> {
    Router::new()
        .route("/", get(handlers::list_jobs))
        .route("/", post(handlers::create_job))
        .route("/:id", get(handlers::get_job))
        .route("/:id", put(handlers::update_job))
        .route("/:id", delete(handlers::delete_job))
}