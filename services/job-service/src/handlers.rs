use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use uuid::Uuid;

use crate::models::{AssignTechnicianRequest, AvailableSlot, AvailableSlotsRequest, CreateJobRequest, DispatchJobRequest, DispatchResponse, Job, JobError, JobResponse, ScheduleJobRequest, UpdateJobRequest};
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

pub async fn schedule_job(
    State(service): State<JobService>,
    Path(id): Path<Uuid>,
    Json(payload): Json<ScheduleJobRequest>,
) -> Result<impl IntoResponse, JobError> {
    let job = service.schedule_job(id, payload.technician_id, payload.scheduled_at).await?;
    Ok(Json(JobResponse::from(job)))
}

pub async fn assign_technician(
    State(service): State<JobService>,
    Path(id): Path<Uuid>,
    Json(payload): Json<AssignTechnicianRequest>,
) -> Result<impl IntoResponse, JobError> {
    let job = service.assign_technician(id, payload.technician_id).await?;
    Ok(Json(JobResponse::from(job)))
}

pub async fn dispatch_job(
    State(service): State<JobService>,
    Json(payload): Json<DispatchJobRequest>,
) -> Result<impl IntoResponse, JobError> {
    let response = service.dispatch_job(payload).await?;
    Ok(Json(response))
}

pub async fn get_available_slots(
    State(service): State<JobService>,
    Json(payload): Json<AvailableSlotsRequest>,
) -> Result<impl IntoResponse, JobError> {
    let slots = service.get_available_slots(
        payload.date,
        payload.duration_hours,
        payload.required_skills,
        payload.location,
    ).await?;
    Ok(Json(slots))
}