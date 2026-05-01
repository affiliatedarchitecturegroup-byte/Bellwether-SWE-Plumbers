use crate::models::{CreateJobRequest, Job, JobError, JobStatus, Priority, UpdateJobRequest};
use sqlx::PgPool;
use uuid::Uuid;

pub struct JobService {
    pool: PgPool,
}

impl JobService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn validate_status_transition(
        &self,
        current_status: &JobStatus,
        new_status: &JobStatus,
    ) -> Result<(), JobError> {
        let valid = match (current_status, new_status) {
            (JobStatus::Draft, JobStatus::Quoted) => true,
            (JobStatus::Quoted, JobStatus::Accepted) => true,
            (JobStatus::Accepted, JobStatus::Scheduled) => true,
            (JobStatus::Scheduled, JobStatus::InProgress) => true,
            (JobStatus::InProgress, JobStatus::Completed) => true,
            (JobStatus::Completed, JobStatus::Invoiced) => true,
            (JobStatus::Invoiced, JobStatus::Closed) => true,
            // Allow cancellation from most states
            (_, JobStatus::Closed) => true,
            _ => false,
        };

        if !valid {
            return Err(JobError::InvalidStatusTransition {
                from: current_status.clone(),
                to: new_status.clone(),
            });
        }

        Ok(())
    }

    pub async fn assign_technician(&self, job_id: Uuid, technician_id: Uuid) -> Result<Job, JobError> {
        let job = sqlx::query_as!(
            Job,
            r#"
            UPDATE jobs
            SET technician_id = $2, status = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            "#,
            job_id,
            technician_id,
            JobStatus::Scheduled as JobStatus,
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(JobError::NotFound)?;

        Ok(job)
    }

    pub async fn update_job_status(&self, job_id: Uuid, new_status: JobStatus) -> Result<Job, JobError> {
        // Get current job
        let current_job = sqlx::query_as!(
            Job,
            r#"
            SELECT
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            FROM jobs WHERE id = $1
            "#,
            job_id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(JobError::NotFound)?;

        // Validate transition
        self.validate_status_transition(&current_job.status, &new_status).await?;

        // Update status and timestamps
        let mut completed_at = current_job.completed_at;
        if new_status == JobStatus::Completed {
            completed_at = Some(chrono::Utc::now());
        }

        let job = sqlx::query_as!(
            Job,
            r#"
            UPDATE jobs
            SET status = $2, completed_at = $3, updated_at = NOW()
            WHERE id = $1
            RETURNING
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            "#,
            job_id,
            new_status as JobStatus,
            completed_at,
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(job)
    }

    pub async fn get_jobs_by_customer(&self, customer_id: Uuid) -> Result<Vec<Job>, JobError> {
        let jobs = sqlx::query_as!(
            Job,
            r#"
            SELECT
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            FROM jobs
            WHERE customer_id = $1
            ORDER BY created_at DESC
            "#,
            customer_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(jobs)
    }

    pub async fn get_jobs_by_technician(&self, technician_id: Uuid) -> Result<Vec<Job>, JobError> {
        let jobs = sqlx::query_as!(
            Job,
            r#"
            SELECT
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            FROM jobs
            WHERE technician_id = $1
            ORDER BY scheduled_at ASC
            "#,
            technician_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(jobs)
    }

    pub async fn create_job(&self, payload: CreateJobRequest) -> Result<Job, JobError> {
        // Validate input
        payload.validate()?;

        // Parse priority
        let priority = match payload.priority.to_lowercase().as_str() {
            "low" => Priority::Low,
            "medium" => Priority::Medium,
            "high" => Priority::High,
            "urgent" => Priority::Urgent,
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
            JobStatus::Draft as JobStatus,
            priority as Priority,
            payload.customer_id,
            payload.address,
            payload.estimated_duration_hours,
            payload.scheduled_at,
            payload.total_cost,
            payload.notes,
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(job)
    }

    pub async fn get_job(&self, id: Uuid) -> Result<Job, JobError> {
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
        .fetch_optional(&self.pool)
        .await?
        .ok_or(JobError::NotFound)?;

        Ok(job)
    }

    pub async fn update_job(&self, id: Uuid, payload: UpdateJobRequest) -> Result<Job, JobError> {
        // Validate input
        payload.validate()?;

        // Parse priority if provided
        let priority = if let Some(ref p) = payload.priority {
            Some(match p.to_lowercase().as_str() {
                "low" => Priority::Low,
                "medium" => Priority::Medium,
                "high" => Priority::High,
                "urgent" => Priority::Urgent,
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
            priority as Option<Priority>,
            payload.technician_id,
            payload.address,
            payload.estimated_duration_hours,
            payload.scheduled_at,
            payload.completed_at,
            payload.total_cost,
            payload.notes,
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(JobError::NotFound)?;

        Ok(job)
    }

    pub async fn delete_job(&self, id: Uuid) -> Result<(), JobError> {
        let result = sqlx::query!("DELETE FROM jobs WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(JobError::NotFound);
        }

        Ok(())
    }

    pub async fn list_jobs(&self) -> Result<Vec<Job>, JobError> {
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
        .fetch_all(&self.pool)
        .await?;

        Ok(jobs)
    }

    pub async fn schedule_job(&self, job_id: Uuid, technician_id: Uuid, scheduled_at: chrono::DateTime<chrono::Utc>) -> Result<Job, JobError> {
        let job = sqlx::query_as!(
            Job,
            r#"
            UPDATE jobs
            SET technician_id = $2, scheduled_at = $3, status = $4, updated_at = NOW()
            WHERE id = $1 AND status = $5
            RETURNING
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            "#,
            job_id,
            technician_id,
            scheduled_at,
            JobStatus::Scheduled as JobStatus,
            JobStatus::Accepted as JobStatus,
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(JobError::NotFound)?;

        Ok(job)
    }

    pub async fn complete_job(&self, job_id: Uuid) -> Result<Job, JobError> {
        let completed_at = chrono::Utc::now();
        let job = sqlx::query_as!(
            Job,
            r#"
            UPDATE jobs
            SET status = $2, completed_at = $3, updated_at = NOW()
            WHERE id = $1 AND status IN ($4, $5)
            RETURNING
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            "#,
            job_id,
            JobStatus::Completed as JobStatus,
            completed_at,
            JobStatus::Scheduled as JobStatus,
            JobStatus::InProgress as JobStatus,
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(JobError::NotFound)?;

        Ok(job)
    }

    pub async fn cancel_job(&self, job_id: Uuid) -> Result<Job, JobError> {
        let job = sqlx::query_as!(
            Job,
            r#"
            UPDATE jobs
            SET status = $2, updated_at = NOW()
            WHERE id = $1 AND status NOT IN ($3, $4, $5)
            RETURNING
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            "#,
            job_id,
            JobStatus::Closed as JobStatus,
            JobStatus::Completed as JobStatus,
            JobStatus::Invoiced as JobStatus,
            JobStatus::Closed as JobStatus,
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(JobError::NotFound)?;

        Ok(job)
    }

    pub async fn get_overdue_jobs(&self) -> Result<Vec<Job>, JobError> {
        let jobs = sqlx::query_as!(
            Job,
            r#"
            SELECT
                id, title, description, status as "status: _",
                priority as "priority: _", customer_id, technician_id,
                address, estimated_duration_hours, scheduled_at,
                completed_at, total_cost, notes, created_at, updated_at
            FROM jobs
            WHERE scheduled_at < NOW() AND status IN ('SCHEDULED', 'IN_PROGRESS')
            ORDER BY scheduled_at ASC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(jobs)
    }
}