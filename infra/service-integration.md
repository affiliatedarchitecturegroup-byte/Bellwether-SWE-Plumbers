# Service Integration Setup

Bellwether SWE Plumbers platform service integration and API gateway configuration.

## Overview

This document outlines the service integration architecture including API gateway setup, inter-service communication patterns, authentication flows, and deployment orchestration.

## Architecture Overview

```
Internet → Kong Gateway → Microservices
                    ↓
            Service Discovery
                    ↓
        Inter-Service Communication
```

## Kong API Gateway

Kong OSS serves as the API gateway providing:

- **Routing**: Request routing to appropriate microservices
- **Authentication**: JWT validation and role-based access
- **Rate Limiting**: Per-service and global rate limits
- **CORS**: Cross-origin request handling
- **Load Balancing**: Service load distribution
- **Monitoring**: Request logging and analytics

### Kong Configuration

Located in `infra/kong/kong.yml`, the configuration defines:

- **Services**: 11 microservices with upstream targets
- **Routes**: API endpoints with path-based routing
- **Plugins**: Authentication, rate limiting, CORS
- **Upstreams**: Load balancing and health checking

### Service Endpoints

| Service | Port | Gateway Path | Authentication |
|---------|------|--------------|----------------|
| auth-service | 8080 | /api/v1/auth | Public (register/login) |
| user-service | 8081 | /api/v1/users | JWT required |
| job-service | 8082 | /api/v1/jobs | JWT required |
| ecommerce-service | 8083 | /api/v1/products, /cart, /orders | JWT for cart/orders |
| erp-service | 8084 | /api/v1/invoices | JWT required |
| inventory-service | 8085 | /api/v1/inventory | JWT required |
| notification-service | 8086 | /api/v1/notifications | JWT required |
| workflow-service | 8087 | /api/v1/boards, /groups, /items | JWT required |
| messaging-service | 8088 | /api/v1/channels, /messages | JWT required |
| ai-service | 8089 | /api/v1/ai | JWT required |

## Inter-Service Communication

### Synchronous Communication

Services communicate synchronously via REST APIs through Kong:

```go
// Example: Job service calling User service
userResponse, err := http.Get("http://kong:8000/api/v1/users/" + userId)
```

### Asynchronous Communication

Services use NATS JetStream for event-driven communication:

```go
// Publishing events
nats.Publish("job.created", jobData)

// Subscribing to events
nats.Subscribe("job.created", func(msg *nats.Msg) {
    // Process job creation event
})
```

### Event Types

| Event | Publisher | Subscribers | Purpose |
|-------|-----------|-------------|---------|
| user.registered | auth-service | user-service, notification-service | User onboarding |
| job.created | job-service | inventory-service, notification-service | Job initialization |
| order.placed | ecommerce-service | inventory-service, erp-service, notification-service | Order fulfillment |
| payment.received | erp-service | notification-service, job-service | Payment confirmation |

## Authentication Flow

### Client Authentication

```
1. Client → Kong Gateway (JWT token)
2. Kong validates JWT with auth-service
3. Kong adds user context headers
4. Request → Target microservice
```

### Service-to-Service Authentication

Services use mutual TLS or API keys for internal communication:

```yaml
# Kong consumer configuration
consumers:
  - username: "bellwether-platform"
    custom_id: "platform-consumer"
    keyauth_credentials:
      - key: "internal-api-key-123"
```

## Service Discovery

Kong provides service discovery through declarative configuration. Services register with Kong via:

- **Static Configuration**: kong.yml file
- **Dynamic Registration**: Service registration on startup
- **Health Checks**: Automatic service health monitoring

## Database Connections

Each service connects to its dedicated database:

| Service | Database | Connection String |
|---------|----------|-------------------|
| auth-service | PostgreSQL | auth_db |
| user-service | PostgreSQL | users_db |
| job-service | PostgreSQL | jobs_db |
| ecommerce-service | MongoDB | ecommerce_dev |
| erp-service | PostgreSQL | erp_db |
| inventory-service | PostgreSQL + Redis | inventory_db + redis |
| notification-service | PostgreSQL + Redis | notification_db + redis |
| workflow-service | PostgreSQL | workflow_db |
| messaging-service | PostgreSQL | messaging_db |
| ai-service | PostgreSQL + Redis | ai_db + redis |

## Caching Strategy

Redis provides multi-level caching:

### Application Cache
```javascript
// User profile cache
redis.set(`user:${userId}`, JSON.stringify(userData), 'EX', 3600);
```

### Session Storage
```javascript
// JWT token blacklist
redis.set(`blacklist:${tokenId}`, 'true', 'EX', 86400);
```

### Queue Management
```javascript
// Notification queue
redis.lpush('notification_queue', JSON.stringify(notification));
```

## Monitoring and Observability

### Kong Monitoring
- Request/response metrics
- Service health status
- Rate limiting statistics
- Error tracking

### Service Monitoring
Each service exposes:
- `/health` - Health check endpoint
- `/metrics` - Prometheus metrics (future)
- Structured logging

### Logging Aggregation
- Centralized logging with correlation IDs
- Log levels: ERROR, WARN, INFO, DEBUG
- Structured JSON logs for analysis

## Deployment Orchestration

### Docker Compose Setup
```bash
# Start all services
pnpm infra:up

# View service logs
pnpm infra:logs

# Stop all services
pnpm infra:down
```

### Service Dependencies
Services start in dependency order:
1. Databases (PostgreSQL, MongoDB, Redis)
2. Core services (auth, user)
3. Business services (job, inventory, ecommerce)
4. Integration services (notification, workflow, messaging)
5. AI services
6. API Gateway (Kong)

## Development Workflow

### Local Development
```bash
# Start infrastructure
pnpm infra:up

# Run migrations
pnpm migrate

# Start individual service
pnpm nx serve auth-service

# Test API through Kong
curl http://localhost:8000/api/v1/auth/health
```

### API Testing
```bash
# Health checks
curl http://localhost:8000/health

# Service-specific endpoints
curl http://localhost:8000/api/v1/auth/health
curl http://localhost:8000/api/v1/jobs/health
```

## Security Considerations

### API Gateway Security
- JWT token validation
- Rate limiting per service
- Request/response transformation
- SSL/TLS termination

### Service Security
- Internal service authentication
- Database connection encryption
- Secret management (future: Infisical)
- Input validation and sanitization

### Network Security
- Service mesh isolation
- Network policies
- Encrypted inter-service communication

## Performance Optimization

### Kong Optimizations
- Request/response caching
- Load balancing algorithms
- Connection pooling
- Request transformation

### Service Optimizations
- Database connection pooling
- Redis caching layers
- Asynchronous processing
- Horizontal scaling support

## Troubleshooting

### Common Issues

**Kong Routing Issues**
```bash
# Check Kong configuration
curl http://localhost:8001/services

# View Kong logs
docker logs bellwether-kong
```

**Service Connection Issues**
```bash
# Check service health
curl http://localhost:8080/health

# View service logs
docker logs bellwether-auth-service
```

**Database Connection Issues**
```bash
# Check database connectivity
docker exec bellwether-postgres pg_isready -U bellwether

# View database logs
docker logs bellwether-postgres
```

## Future Enhancements

- **Service Mesh**: Istio integration
- **Circuit Breakers**: Resilience patterns
- **API Versioning**: Versioned API endpoints
- **GraphQL Gateway**: Unified API interface
- **Real-time Monitoring**: Grafana dashboards
- **Automated Testing**: Integration test suites