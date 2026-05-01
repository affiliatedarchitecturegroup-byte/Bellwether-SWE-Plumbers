use crate::models::{CreateJobRequest, DispatchJobRequest, DispatchResponse, Job, JobError, JobResponse, JobStatus, Priority, UpdateJobRequest};
use reqwest::Client;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

pub struct JobService {
    pool: PgPool,
    http_client: Client,
    ai_service_url: String,
}

impl JobService {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            http_client: Client::new(),
            ai_service_url: std::env::var("AI_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:8089".to_string()),
        }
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

    pub async fn dispatch_job(&self, payload: DispatchJobRequest) -> Result<DispatchResponse, JobError> {
        // First create the job
        let create_request = CreateJobRequest {
            title: payload.title.clone(),
            description: payload.description.clone(),
            priority: payload.priority.clone(),
            customer_id: payload.customer_id,
            address: payload.address.clone(),
            estimated_duration_hours: Some(payload.estimated_duration_hours),
            scheduled_at: payload.scheduled_at,
            total_cost: payload.total_cost,
            notes: payload.notes.clone(),
        };

        let job = self.create_job(create_request).await?;

        // Prepare AI dispatch request
        let dispatch_request = json!({
            "required_skills": payload.required_skills.unwrap_or_default(),
            "location": payload.address,
            "urgency": payload.urgency.unwrap_or_else(|| "medium".to_string()),
            "scheduled_time": payload.scheduled_at,
            "estimated_duration_hours": payload.estimated_duration_hours
        });

        // Call AI dispatch service
        let ai_response = match self.http_client
            .post(&format!("{}/api/v1/ai/dispatch", self.ai_service_url))
            .json(&dispatch_request)
            .send()
            .await
        {
            Ok(response) => {
                if response.status().is_success() {
                    match response.json::<serde_json::Value>().await {
                        Ok(data) => Some(data),
                        Err(_) => None,
                    }
                } else {
                    None
                }
            }
            Err(_) => None,
        };

        // Parse AI response and assign technician if available
        let (technician_id, technician_name, confidence_score, estimated_arrival, reasoning) = if let Some(ai_data) = ai_response {
            let tech_id = ai_data.get("technician_id")
                .and_then(|v| v.as_str())
                .and_then(|s| Uuid::parse_str(s).ok());

            let tech_name = ai_data.get("technician_name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            let confidence = ai_data.get("confidence_score")
                .and_then(|v| v.as_f64())
                .map(|f| f as f32);

            let arrival = ai_data.get("estimated_arrival")
                .and_then(|v| v.as_str())
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&chrono::Utc));

            let reasoning_vec = ai_data.get("reasoning")
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter()
                    .filter_map(|v| v.as_str())
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                );

            (tech_id, tech_name, confidence, arrival, reasoning_vec)
        } else {
            (None, None, None, None, Some(vec!["AI service unavailable".to_string()]))
        };

        // Assign technician if AI provided one
        let final_job = if let Some(tech_id) = technician_id {
            // Schedule the job with the assigned technician
            let scheduled_time = payload.scheduled_at
                .unwrap_or_else(|| chrono::Utc::now() + chrono::Duration::hours(1));

            match self.schedule_job(job.id, tech_id, scheduled_time).await {
                Ok(scheduled_job) => scheduled_job,
                Err(_) => job, // Fallback to created job if scheduling fails
            }
        } else {
            job
        };

        let response = DispatchResponse {
            job: JobResponse::from(final_job),
            technician_id,
            technician_name,
            confidence_score,
            estimated_arrival,
            reasoning,
        };

        Ok(response)
    }

    pub async fn get_available_slots(&self, date: chrono::NaiveDate, duration_hours: f32, _required_skills: Option<Vec<String>>, _location: Option<serde_json::Value>) -> Result<Vec<crate::models::AvailableSlot>, JobError> {
        // For now, return mock available slots for demonstration
        // In a real implementation, this would query technician schedules and availability

        let start_of_day = chrono::NaiveDateTime::new(date, chrono::NaiveTime::from_hms_opt(8, 0, 0).unwrap())
            .and_local_timezone(chrono::Utc)
            .unwrap();

        let mut slots = Vec::new();

        // Mock 3 technicians with available slots
        let technicians = vec![
            (uuid::Uuid::new_v4(), "John Smith".to_string()),
            (uuid::Uuid::new_v4(), "Sarah Johnson".to_string()),
            (uuid::Uuid::new_v4(), "Mike Wilson".to_string()),
        ];

        for (i, (tech_id, tech_name)) in technicians.into_iter().enumerate() {
            // Create slots every 2 hours from 8 AM to 4 PM
            let mut current_time = start_of_day + chrono::Duration::hours(i as i64 * 2);

            while current_time < start_of_day + chrono::Duration::hours(8) {
                let end_time = current_time + chrono::Duration::hours(duration_hours as i64);

                // Check if slot conflicts with existing jobs
                let has_conflict = sqlx::query!(
                    r#"
                    SELECT COUNT(*) as count
                    FROM jobs
                    WHERE technician_id = $1
                    AND status IN ('SCHEDULED', 'IN_PROGRESS')
                    AND (
                        (scheduled_at <= $2 AND scheduled_at + INTERVAL '1 hour' * estimated_duration_hours > $2) OR
                        (scheduled_at < $3 AND scheduled_at + INTERVAL '1 hour' * estimated_duration_hours >= $3) OR
                        ($2 <= scheduled_at AND $3 >= scheduled_at + INTERVAL '1 hour' * estimated_duration_hours)
                    )
                    "#,
                    tech_id,
                    current_time,
                    end_time,
                )
                .fetch_one(&self.pool)
                .await?
                .count > Some(0);

                if !has_conflict {
                    slots.push(crate::models::AvailableSlot {
                        start_time: current_time,
                        end_time,
                        technician_id: tech_id,
                        technician_name: tech_name.clone(),
                    });
                }

                current_time = current_time + chrono::Duration::hours(2);
            }
        }

        Ok(slots)
    }

    pub async fn check_technician_availability(&self, technician_id: Uuid, start_time: chrono::DateTime<chrono::Utc>, duration_hours: f32) -> Result<bool, JobError> {
        let end_time = start_time + chrono::Duration::hours(duration_hours as i64);

        let conflicting_jobs = sqlx::query!(
            r#"
            SELECT COUNT(*) as count
            FROM jobs
            WHERE technician_id = $1
            AND status IN ('SCHEDULED', 'IN_PROGRESS')
            AND (
                (scheduled_at <= $2 AND scheduled_at + INTERVAL '1 hour' * estimated_duration_hours > $2) OR
                (scheduled_at < $3 AND scheduled_at + INTERVAL '1 hour' * estimated_duration_hours >= $3) OR
                ($2 <= scheduled_at AND $3 >= scheduled_at + INTERVAL '1 hour' * estimated_duration_hours)
            )
            "#,
            technician_id,
            start_time,
            end_time,
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(conflicting_jobs.count == Some(0))
    }
}