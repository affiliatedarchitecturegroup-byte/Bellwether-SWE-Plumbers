use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{CreateJobRequest, Job, JobError, JobResponse, UpdateJobRequest};

pub async fn create_job(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateJobRequest>,
) -> Result<impl IntoResponse, JobError> {
    // Validate input
    payload.validate()?;

    // Parse priority
    let priority = match payload.priority.to_lowercase().as_str() {
        "low" => crate::models::Priority::Low,
        "medium" => crate::models::Priority::Medium,
        "high" => crate::models::Priority::High,
        "urgent" => crate::models::Priority::Urgent,
        _ => return Err(JobError::InvalidPriority(payload.priority)),
    };

    // Create job
    let job = sqlx::query_as!(
        Job,
        r#"
        INSERT INTO jobs (
            title, description, status, priority, customer_id,
            address, estimated_duration_hours, scheduled_at, total_cost, notes
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING
            id, title, description, status as "status: _",
            priority as "priority: _", customer_id, technician_id,
            address, estimated_duration_hours, scheduled_at,
            completed_at, total_cost, notes, created_at, updated_at
        "#,
        payload.title,
        payload.description,
        crate::models::JobStatus::Draft as crate::models::JobStatus,
        priority as crate::models::Priority,
        payload.customer_id,
        payload.address,
        payload.estimated_duration_hours,
        payload.scheduled_at,
        payload.total_cost,
        payload.notes,
    )
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(JobResponse::from(job))))
}

pub async fn get_job(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, JobError> {
    let job = sqlx::query_as!(
        Job,
        r#"
        SELECT
            id, title, description, status as "status: _",
            priority as "priority: _", customer_id, technician_id,
            address, estimated_duration_hours, scheduled_at,
            completed_at, total_cost, notes, created_at, updated_at
        FROM jobs
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or(JobError::NotFound)?;

    Ok(Json(JobResponse::from(job)))
}

pub async fn update_job(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateJobRequest>,
) -> Result<impl IntoResponse, JobError> {
    // Validate input
    payload.validate()?;

    // Parse priority if provided
    let priority = if let Some(ref p) = payload.priority {
        Some(match p.to_lowercase().as_str() {
            "low" => crate::models::Priority::Low,
            "medium" => crate::models::Priority::Medium,
            "high" => crate::models::Priority::High,
            "urgent" => crate::models::Priority::Urgent,
            _ => return Err(JobError::InvalidPriority(p.clone())),
        })
    } else {
        None
    };

    // Update job
    let job = sqlx::query_as!(
        Job,
        r#"
        UPDATE jobs
        SET
            title = COALESCE($2, title),
            description = COALESCE($3, description),
            priority = COALESCE($4, priority),
            technician_id = COALESCE($5, technician_id),
            address = COALESCE($6, address),
            estimated_duration_hours = COALESCE($7, estimated_duration_hours),
            scheduled_at = COALESCE($8, scheduled_at),
            completed_at = COALESCE($9, completed_at),
            total_cost = COALESCE($10, total_cost),
            notes = COALESCE($11, notes),
            updated_at = NOW()
        WHERE id = $1
        RETURNING
            id, title, description, status as "status: _",
            priority as "priority: _", customer_id, technician_id,
            address, estimated_duration_hours, scheduled_at,
            completed_at, total_cost, notes, created_at, updated_at
        "#,
        id,
        payload.title,
        payload.description,
        priority as Option<crate::models::Priority>,
        payload.technician_id,
        payload.address,
        payload.estimated_duration_hours,
        payload.scheduled_at,
        payload.completed_at,
        payload.total_cost,
        payload.notes,
    )
    .fetch_optional(&pool)
    .await?
    .ok_or(JobError::NotFound)?;

    Ok(Json(JobResponse::from(job)))
}

pub async fn delete_job(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, JobError> {
    let result = sqlx::query!("DELETE FROM jobs WHERE id = $1", id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(JobError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_jobs(
    State(pool): State<PgPool>,
) -> Result<impl IntoResponse, JobError> {
    let jobs = sqlx::query_as!(
        Job,
        r#"
        SELECT
            id, title, description, status as "status: _",
            priority as "priority: _", customer_id, technician_id,
            address, estimated_duration_hours, scheduled_at,
            completed_at, total_cost, notes, created_at, updated_at
        FROM jobs
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(&pool)
    .await?;

    let responses: Vec<JobResponse> = jobs.into_iter().map(JobResponse::from).collect();

    Ok(Json(responses))
}