use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::models::{CreateJobRequest, Job, JobError, JobResponse, UpdateJobRequest};
use crate::services::JobService;

pub async fn create_job(
    State(service): State<JobService>,
    Json(payload): Json<CreateJobRequest>,
) -> Result<impl IntoResponse, JobError> {
    let job = service.create_job(payload).await?;
    Ok((StatusCode::CREATED, Json(JobResponse::from(job))))
}

pub async fn get_job(
    State(service): State<JobService>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, JobError> {
    let job = service.get_job(id).await?;
    Ok(Json(JobResponse::from(job)))
}

pub async fn update_job(
    State(service): State<JobService>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateJobRequest>,
) -> Result<impl IntoResponse, JobError> {
    let job = service.update_job(id, payload).await?;
    Ok(Json(JobResponse::from(job)))
}

pub async fn delete_job(
    State(service): State<JobService>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, JobError> {
    service.delete_job(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_jobs(
    State(service): State<JobService>,
) -> Result<impl IntoResponse, JobError> {
    let jobs = service.list_jobs().await?;
    let responses: Vec<JobResponse> = jobs.into_iter().map(JobResponse::from).collect();
    Ok(Json(responses))
}