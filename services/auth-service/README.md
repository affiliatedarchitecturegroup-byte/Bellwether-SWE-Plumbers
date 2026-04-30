# Auth Service

Bellwether SWE Plumbers authentication and authorization microservice.

## Overview

The auth service handles user authentication, authorization, and session management using JWT tokens. Built with Go, it provides RESTful APIs for user registration, login, token refresh, and profile management.

## Architecture

- **Language**: Go 1.23
- **Database**: PostgreSQL (auth_db)
- **Authentication**: JWT with access/refresh token pattern
- **Authorization**: Role-based access control (RBAC)
- **Security**: bcrypt password hashing, secure token handling

## Supported Roles

- `admin` - Full system access
- `manager` - Operational management
- `technician` - Field operations
- `client` - Customer access
- `trade` - Trade contractor
- `retail` - Public retail

## API Endpoints

### Public Endpoints

- `POST /api/v1/auth/register` - User registration
- `POST /api/v1/auth/login` - User login

### Protected Endpoints

- `GET /api/v1/auth/me` - Get user profile
- `POST /api/v1/auth/refresh` - Refresh access token
- `POST /api/v1/auth/logout` - Logout (invalidate tokens)

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8080 | Service port |
| `DATABASE_URL` | postgres://bellwether:bellwether123@localhost:5432/auth_db | PostgreSQL connection |
| `JWT_SECRET` | your-secret-key-change-in-production | JWT signing secret |

## Development

```bash
# Install dependencies
pnpm nx deps auth-service

# Run service
pnpm nx serve auth-service

# Run tests
pnpm nx test auth-service

# Lint code
pnpm nx lint auth-service
```

## Database Schema

```sql
-- Users table (example - full schema TBD)
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    first_name VARCHAR(100),
    last_name VARCHAR(100),
    role VARCHAR(50) NOT NULL,
    active BOOLEAN DEFAULT true,
    created_at TIMESTAMP DEFAULT NOW(),
    updated_at TIMESTAMP DEFAULT NOW()
);
```

## Security Features

- JWT tokens with 15-minute expiration
- Refresh tokens with 7-day expiration
- bcrypt password hashing
- Role-based access control
- Input validation and sanitization
- Rate limiting (handled by Kong gateway)

## Future Enhancements

- MFA (TOTP) support
- OAuth2 social login (Google, Microsoft)
- Password reset flows
- Audit logging
- Session management
- Multi-tenant support