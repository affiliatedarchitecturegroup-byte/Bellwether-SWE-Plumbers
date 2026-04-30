# Job Service

Bellwether SWE Plumbers job management microservice.

## Overview

The job service handles job lifecycle management, from creation to completion. Built with Rust and Axum, it provides RESTful APIs for job CRUD operations with full state machine support.

## Architecture

- **Language**: Rust 1.78+
- **Framework**: Axum (async web framework)
- **Database**: PostgreSQL (jobs_db)
- **ORM**: SQLx (async SQL toolkit)
- **Validation**: Validator crate
- **Logging**: Tracing

## Job Lifecycle

Jobs follow a strict state machine:

```
DRAFT → QUOTED → ACCEPTED → SCHEDULED → IN_PROGRESS → COMPLETED → INVOICED → CLOSED
```

## Features

- Job CRUD operations
- State machine validation
- Priority management (Low, Medium, High, Urgent)
- Technician assignment
- Scheduling and time tracking
- Cost estimation and tracking
- Address and location data
- Comprehensive validation
- Async database operations

## API Endpoints

### Public Endpoints

- `GET /api/v1/jobs` - List all jobs
- `POST /api/v1/jobs` - Create new job
- `GET /api/v1/jobs/:id` - Get job by ID
- `PUT /api/v1/jobs/:id` - Update job
- `DELETE /api/v1/jobs/:id` - Delete job

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8082 | Service port |
| `DATABASE_URL` | postgres://bellwether:bellwether123@localhost:5432/jobs_db | PostgreSQL connection |
| `RUST_ENV` | development | Environment (development/production) |
| `RUST_LOG` | job_service=debug,tower_http=debug | Logging level |

## Development

```bash
# Install dependencies
pnpm nx deps job-service

# Run service
pnpm nx serve job-service

# Run tests
pnpm nx test job-service

# Lint code
pnpm nx lint job-service
```

## Database Schema

```sql
-- Jobs table
CREATE TYPE job_status AS ENUM (
    'DRAFT', 'QUOTED', 'ACCEPTED', 'SCHEDULED',
    'IN_PROGRESS', 'COMPLETED', 'INVOICED', 'CLOSED'
);

CREATE TYPE priority AS ENUM ('LOW', 'MEDIUM', 'HIGH', 'URGENT');

CREATE TABLE jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title VARCHAR(200) NOT NULL,
    description TEXT NOT NULL,
    status job_status NOT NULL DEFAULT 'DRAFT',
    priority priority NOT NULL DEFAULT 'MEDIUM',
    customer_id UUID NOT NULL,
    technician_id UUID,
    address JSONB NOT NULL,
    estimated_duration_hours REAL,
    scheduled_at TIMESTAMP WITH TIME ZONE,
    completed_at TIMESTAMP WITH TIME ZONE,
    total_cost DECIMAL(10,2),
    notes TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_jobs_status ON jobs(status);
CREATE INDEX idx_jobs_customer_id ON jobs(customer_id);
CREATE INDEX idx_jobs_technician_id ON jobs(technician_id);
CREATE INDEX idx_jobs_scheduled_at ON jobs(scheduled_at);
CREATE INDEX idx_jobs_created_at ON jobs(created_at);
```

## Request/Response Examples

### Create Job
```json
POST /api/v1/jobs
{
  "title": "Kitchen Plumbing Repair",
  "description": "Fix leaking faucet and replace pipes under sink",
  "priority": "high",
  "customer_id": "550e8400-e29b-41d4-a716-446655440000",
  "address": {
    "street": "123 Main St",
    "city": "Johannesburg",
    "province": "Gauteng",
    "postalCode": "2001",
    "country": "South Africa"
  },
  "estimated_duration_hours": 2.5,
  "scheduled_at": "2026-05-01T09:00:00Z",
  "total_cost": 1500.00,
  "notes": "Customer prefers morning appointment"
}
```

### Response
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440001",
  "title": "Kitchen Plumbing Repair",
  "description": "Fix leaking faucet and replace pipes under sink",
  "status": "DRAFT",
  "priority": "HIGH",
  "customer_id": "550e8400-e29b-41d4-a716-446655440000",
  "technician_id": null,
  "address": {
    "street": "123 Main St",
    "city": "Johannesburg",
    "province": "Gauteng",
    "postalCode": "2001",
    "country": "South Africa"
  },
  "estimated_duration_hours": 2.5,
  "scheduled_at": "2026-05-01T09:00:00Z",
  "completed_at": null,
  "total_cost": 1500.00,
  "notes": "Customer prefers morning appointment",
  "created_at": "2026-04-30T22:00:00Z",
  "updated_at": "2026-04-30T22:00:00Z"
}
```

## State Machine Rules

| From Status | To Status | Conditions |
|-------------|-----------|------------|
| DRAFT | QUOTED | Quote prepared |
| QUOTED | ACCEPTED | Customer accepts quote |
| ACCEPTED | SCHEDULED | Technician assigned, time booked |
| SCHEDULED | IN_PROGRESS | Work begins |
| IN_PROGRESS | COMPLETED | Work finished |
| COMPLETED | INVOICED | Invoice generated |
| INVOICED | CLOSED | Payment received |

## Error Handling

All errors follow a consistent format:

```json
{
  "error": "Error message",
  "code": 400
}
```

Common HTTP status codes:
- `200` - Success
- `201` - Created
- `400` - Bad Request (validation errors)
- `404` - Not Found
- `500` - Internal Server Error

## Security Features

- Input validation with Validator crate
- SQL injection prevention with parameterized queries
- CORS configuration
- Structured logging (no sensitive data leakage)
- UUID primary keys for security

## Future Enhancements

- Job status transition validation
- Automatic notifications on status changes
- Job history and audit trail
- File attachments (photos, documents)
- Bulk operations
- Advanced filtering and search
- Real-time updates via WebSocket
- Integration with calendar systems