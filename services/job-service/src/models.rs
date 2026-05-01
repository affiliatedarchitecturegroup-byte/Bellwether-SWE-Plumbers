use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Job {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: JobStatus,
    pub priority: Priority,
    pub customer_id: Uuid,
    pub technician_id: Option<Uuid>,
    pub address: serde_json::Value, // JSON object for address
    pub estimated_duration_hours: Option<f32>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub total_cost: Option<f64>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "job_status", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JobStatus {
    Draft,
    Quoted,
    Accepted,
    Scheduled,
    InProgress,
    Completed,
    Invoiced,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "priority", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Priority {
    Low,
    Medium,
    High,
    Urgent,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateJobRequest {
    #[validate(length(min = 1, max = 200))]
    pub title: String,
    #[validate(length(min = 1, max = 2000))]
    pub description: String,
    #[validate(length(min = 1))]
    pub priority: String, // Will be parsed to Priority enum
    pub customer_id: Uuid,
    pub address: serde_json::Value,
    #[validate(range(min = 0.1, max = 100.0))]
    pub estimated_duration_hours: Option<f32>,
    pub scheduled_at: Option<DateTime<Utc>>,
    #[validate(range(min = 0.0))]
    pub total_cost: Option<f64>,
    #[validate(length(max = 1000))]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateJobRequest {
    #[validate(length(min = 1, max = 200))]
    pub title: Option<String>,
    #[validate(length(min = 1, max = 2000))]
    pub description: Option<String>,
    pub priority: Option<String>,
    pub technician_id: Option<Uuid>,
    pub address: Option<serde_json::Value>,
    #[validate(range(min = 0.1, max = 100.0))]
    pub estimated_duration_hours: Option<f32>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    #[validate(range(min = 0.0))]
    pub total_cost: Option<f64>,
    #[validate(length(max = 1000))]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResponse {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: JobStatus,
    pub priority: Priority,
    pub customer_id: Uuid,
    pub technician_id: Option<Uuid>,
    pub address: serde_json::Value,
    pub estimated_duration_hours: Option<f32>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub total_cost: Option<f64>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Job> for JobResponse {
    fn from(job: Job) -> Self {
        JobResponse {
            id: job.id,
            title: job.title,
            description: job.description,
            status: job.status,
            priority: job.priority,
            customer_id: job.customer_id,
            technician_id: job.technician_id,
            address: job.address,
            estimated_duration_hours: job.estimated_duration_hours,
            scheduled_at: job.scheduled_at,
            completed_at: job.completed_at,
            total_cost: job.total_cost,
            notes: job.notes,
            created_at: job.created_at,
            updated_at: job.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ScheduleJobRequest {
    pub technician_id: Uuid,
    #[validate(range(min = 0.1, max = 24.0))]
    pub estimated_duration_hours: f32,
    pub scheduled_at: DateTime<Utc>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AssignTechnicianRequest {
    pub technician_id: Uuid,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct DispatchJobRequest {
    #[validate(length(min = 1))]
    pub title: String,
    #[validate(length(min = 1, max = 2000))]
    pub description: String,
    #[validate(length(min = 1))]
    pub priority: String,
    pub customer_id: Uuid,
    pub address: serde_json::Value,
    #[validate(range(min = 0.1, max = 24.0))]
    pub estimated_duration_hours: f32,
    pub scheduled_at: Option<DateTime<Utc>>,
    #[validate(range(min = 0.0))]
    pub total_cost: Option<f64>,
    pub notes: Option<String>,
    pub required_skills: Option<Vec<String>>,
    pub urgency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DispatchResponse {
    pub job: JobResponse,
    pub technician_id: Option<Uuid>,
    pub technician_name: Option<String>,
    pub confidence_score: Option<f32>,
    pub estimated_arrival: Option<DateTime<Utc>>,
    pub reasoning: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AvailableSlot {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub technician_id: Uuid,
    pub technician_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AvailableSlotsRequest {
    pub date: chrono::NaiveDate,
    pub duration_hours: f32,
    pub required_skills: Option<Vec<String>>,
    pub location: Option<serde_json::Value>,
}

#[derive(Debug, thiserror::Error)]
pub enum JobError {
    #[error("Job not found")]
    NotFound,
    #[error("Invalid status transition from {from:?} to {to:?}")]
    InvalidStatusTransition { from: JobStatus, to: JobStatus },
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Validation error: {0}")]
    Validation(#[from] validator::ValidationErrors),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Invalid priority: {0}")]
    InvalidPriority(String),
    #[error("Invalid UUID: {0}")]
    InvalidUuid(#[from] uuid::Error),
}