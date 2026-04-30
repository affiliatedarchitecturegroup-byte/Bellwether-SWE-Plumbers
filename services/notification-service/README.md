# Notification Service

Bellwether SWE Plumbers notification microservice for multi-channel communication.

## Overview

The notification service handles all outbound communications including email, SMS, push notifications, and in-app messages. Built with Go, it provides RESTful APIs for sending notifications and tracking delivery status using PostgreSQL for persistence and Redis for queuing.

## Architecture

- **Language**: Go 1.23
- **Database**: PostgreSQL (notification_db)
- **Queue**: Redis
- **Email**: SMTP (SendGrid/Gmail)
- **SMS**: Twilio API
- **Push**: FCM (Firebase Cloud Messaging)

## Features

- Multi-channel notifications (email, SMS, push, in-app)
- Notification templates and personalization
- Delivery status tracking
- Redis-based queuing for reliability
- Priority-based message handling
- Bulk notification sending
- Notification history and analytics

## Notification Types

- `job_assigned` - Technician job assignments
- `job_completed` - Job completion confirmations
- `invoice_sent` - Invoice delivery notifications
- `payment_received` - Payment confirmations
- `low_stock` - Inventory alerts
- `system_alert` - System maintenance notifications

## Channels

- **Email**: SMTP with HTML templates
- **SMS**: Twilio API for reliable delivery
- **Push**: FCM for mobile notifications
- **In-App**: Database-stored notifications

## API Endpoints

### Core Endpoints

- `POST /api/v1/notifications/send` - Send notification
- `GET /api/v1/notifications/status/{id}` - Get delivery status

### Future Endpoints

- `GET /api/v1/notifications` - List notifications
- `POST /api/v1/notifications/bulk` - Send bulk notifications
- `GET /api/v1/templates` - List notification templates

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8086 | Service port |
| `DATABASE_URL` | postgres://bellwether:bellwether123@localhost:5432/notification_db | PostgreSQL connection |
| `REDIS_URL` | localhost:6379 | Redis connection |
| `GO_ENV` | development | Environment |
| `LOG_LEVEL` | info | Logging level |

### Email Configuration
| Variable | Description |
|----------|-------------|
| `SMTP_HOST` | SMTP server host |
| `SMTP_PORT` | SMTP server port |
| `SMTP_USERNAME` | SMTP authentication username |
| `SMTP_PASSWORD` | SMTP authentication password |
| `FROM_EMAIL` | Sender email address |

### SMS Configuration
| Variable | Description |
|----------|-------------|
| `TWILIO_SID` | Twilio Account SID |
| `TWILIO_TOKEN` | Twilio Auth Token |
| `TWILIO_FROM` | Twilio phone number |

### Push Configuration
| Variable | Description |
|----------|-------------|
| `FCM_KEY` | Firebase Cloud Messaging server key |

## Development

```bash
# Install dependencies
pnpm nx deps notification-service

# Run service
pnpm nx serve notification-service

# Run tests
pnpm nx test notification-service

# Lint code
pnpm nx lint notification-service
```

## Database Schema

```sql
-- Notifications table
CREATE TYPE notification_type AS ENUM (
    'job_assigned', 'job_completed', 'invoice_sent', 'payment_received',
    'low_stock', 'system_alert'
);

CREATE TYPE notification_channel AS ENUM ('email', 'sms', 'push', 'in_app');

CREATE TYPE notification_status AS ENUM ('pending', 'sent', 'delivered', 'failed', 'read');

CREATE TYPE notification_priority AS ENUM ('low', 'normal', 'high', 'urgent');

CREATE TABLE notifications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL,
    type notification_type NOT NULL,
    channel notification_channel NOT NULL,
    title VARCHAR(255) NOT NULL,
    message TEXT NOT NULL,
    status notification_status NOT NULL DEFAULT 'pending',
    priority notification_priority NOT NULL DEFAULT 'normal',
    metadata JSONB,
    sent_at TIMESTAMP WITH TIME ZONE,
    delivered_at TIMESTAMP WITH TIME ZONE,
    read_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Notification templates
CREATE TABLE notification_templates (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    type notification_type NOT NULL,
    subject VARCHAR(255),
    body TEXT NOT NULL,
    variables TEXT[],
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_notifications_user_id ON notifications(user_id);
CREATE INDEX idx_notifications_type ON notifications(type);
CREATE INDEX idx_notifications_channel ON notifications(channel);
CREATE INDEX idx_notifications_status ON notifications(status);
CREATE INDEX idx_notifications_created_at ON notifications(created_at);
```

## API Examples

### Send Notification

```json
POST /api/v1/notifications/send
{
  "userId": "550e8400-e29b-41d4-a716-446655440000",
  "type": "job_assigned",
  "channels": ["email", "sms", "push"],
  "title": "New Job Assigned",
  "message": "You have been assigned a new plumbing job at 123 Main St, Johannesburg",
  "priority": "high",
  "metadata": {
    "jobId": "job-12345",
    "customerName": "ABC Construction",
    "scheduledDate": "2026-05-01"
  }
}
```

### Response

```json
{
  "message": "Notifications queued successfully",
  "notifications": 3,
  "channels": ["email", "sms", "push"]
}
```

## Notification Templates

Templates support variable substitution:

```
Subject: New Job Assigned - {{customerName}}

Dear {{technicianName}},

You have been assigned a new job:
- Customer: {{customerName}}
- Address: {{address}}
- Scheduled: {{scheduledDate}}
- Priority: {{priority}}

Please confirm receipt and prepare necessary equipment.

Best regards,
Bellwether SWE Team
```

## Queue Management

Redis is used for reliable message queuing:

- **email_queue**: Email notifications
- **sms_queue**: SMS notifications
- **push_queue**: Push notifications
- **retry_queue**: Failed message retries

## Delivery Tracking

All notifications track delivery status:

- **Pending**: Queued for sending
- **Sent**: Successfully sent to provider
- **Delivered**: Confirmed delivery (where supported)
- **Failed**: Delivery failed
- **Read**: User interaction confirmed

## Rate Limiting

Built-in rate limiting prevents spam:

- Email: 100/hour per recipient
- SMS: 10/minute per recipient
- Push: 50/minute per device

## Security Features

- Input validation and sanitization
- SQL injection prevention
- Authentication for API access
- Message encryption at rest
- Audit logging for all notifications

## Integration Points

- **auth-service**: User contact information
- **user-service**: User preferences and device tokens
- **job-service**: Job assignment notifications
- **erp-service**: Invoice and payment notifications
- **inventory-service**: Low stock alerts

## Future Enhancements

- Advanced template engine (Handlebars)
- A/B testing for notification content
- Delivery time optimization
- User preference learning
- Multi-language support
- Notification campaigns and scheduling
- Real-time delivery webhooks
- Notification analytics dashboard