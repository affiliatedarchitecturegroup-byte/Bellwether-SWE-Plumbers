# User Service

Bellwether SWE Plumbers user management microservice.

## Overview

The user service handles user profile management, preferences, and user data operations. Built with TypeScript and Express, it provides RESTful APIs for CRUD operations on user entities.

## Architecture

- **Language**: TypeScript/Node.js
- **Framework**: Express.js
- **Database**: PostgreSQL (users_db)
- **Validation**: Joi schemas
- **Logging**: Winston
- **Security**: Helmet, CORS

## Features

- User profile CRUD operations
- Address management
- User preferences (notifications, language, timezone)
- Email/phone validation
- Comprehensive error handling
- Structured logging

## API Endpoints

### Public Endpoints

- `POST /api/v1/users` - Create new user

### Protected Endpoints

- `GET /api/v1/users/me` - Get current user profile
- `GET /api/v1/users/:id` - Get user by ID
- `PUT /api/v1/users/:id` - Update user
- `DELETE /api/v1/users/:id` - Delete user

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8081 | Service port |
| `DB_HOST` | localhost | PostgreSQL host |
| `DB_PORT` | 5432 | PostgreSQL port |
| `DB_NAME` | users_db | Database name |
| `DB_USER` | bellwether | Database user |
| `DB_PASSWORD` | bellwether123 | Database password |
| `DB_SSL` | false | Enable SSL |
| `NODE_ENV` | development | Environment |
| `LOG_LEVEL` | info | Logging level |
| `ALLOWED_ORIGINS` | http://localhost:3000 | CORS allowed origins |

## Development

```bash
# Install dependencies
pnpm nx deps user-service

# Run service
pnpm nx serve user-service

# Run tests
pnpm nx test user-service

# Lint code
pnpm nx lint user-service
```

## Database Schema

```sql
-- Users table
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    first_name VARCHAR(100) NOT NULL,
    last_name VARCHAR(100) NOT NULL,
    avatar TEXT,
    phone VARCHAR(20),
    address JSONB,
    preferences JSONB NOT NULL DEFAULT '{
      "notifications": {"email": true, "sms": false, "push": true},
      "language": "en",
      "timezone": "Africa/Johannesburg"
    }',
    active BOOLEAN DEFAULT true,
    email_verified BOOLEAN DEFAULT false,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_active ON users(active);
```

## Request/Response Examples

### Create User
```json
POST /api/v1/users
{
  "email": "john.doe@example.com",
  "firstName": "John",
  "lastName": "Doe",
  "phone": "+27123456789",
  "address": {
    "street": "123 Main St",
    "city": "Johannesburg",
    "province": "Gauteng",
    "postalCode": "2001",
    "country": "South Africa"
  },
  "preferences": {
    "notifications": {
      "email": true,
      "sms": true,
      "push": false
    },
    "language": "en",
    "timezone": "Africa/Johannesburg"
  }
}
```

### Response
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "john.doe@example.com",
  "firstName": "John",
  "lastName": "Doe",
  "phone": "+27123456789",
  "address": {
    "street": "123 Main St",
    "city": "Johannesburg",
    "province": "Gauteng",
    "postalCode": "2001",
    "country": "South Africa"
  },
  "preferences": {
    "notifications": {
      "email": true,
      "sms": true,
      "push": false
    },
    "language": "en",
    "timezone": "Africa/Johannesburg"
  },
  "active": true,
  "emailVerified": false,
  "createdAt": "2026-04-30T21:50:50.000Z",
  "updatedAt": "2026-04-30T21:50:50.000Z"
}
```

## Error Handling

All errors follow a consistent format:

```json
{
  "success": false,
  "error": "Error message",
  "details": ["Validation error details"] // optional
}
```

Common HTTP status codes:
- `200` - Success
- `201` - Created
- `400` - Bad Request (validation errors)
- `401` - Unauthorized
- `404` - Not Found
- `409` - Conflict (duplicate email)
- `500` - Internal Server Error

## Security Features

- Input validation with Joi
- SQL injection prevention with parameterized queries
- CORS configuration
- Helmet security headers
- Structured error responses (no sensitive data leakage)
- Request logging

## Future Enhancements

- Avatar upload and processing
- User search and filtering
- Bulk operations
- User roles and permissions
- Profile verification
- GDPR compliance (data export/deletion)
- Multi-tenant support