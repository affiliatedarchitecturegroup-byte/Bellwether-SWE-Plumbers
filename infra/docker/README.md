# Bellwether SWE Infrastructure — Development Setup

This directory contains the infrastructure configuration for local development.

## Quick Start

```bash
# Start all infrastructure services
pnpm infra:up

# Check service health
pnpm infra:logs

# Stop infrastructure
pnpm infra:down
```

## Services Included

| Service | Port | Purpose | Database |
|---------|------|---------|----------|
| PostgreSQL | 5432 | Primary relational DB | bellwether_dev |
| MongoDB | 27017 | Document DB for ecommerce | ecommerce_dev |
| Redis | 6379 | Cache, sessions, queues | — |
| ClickHouse | 8123/9000 | Analytics & time-series | analytics_dev |
| Meilisearch | 7700 | Full-text search | — |
| NATS JetStream | 4222/8222 | Message broker | — |
| IPFS | 4001/5001/8080 | Decentralized storage | — |
| MailHog | 1025/8025 | Email testing | — |

## Default Credentials

| Service | Username | Password | Database |
|---------|----------|----------|----------|
| PostgreSQL | bellwether | bellwether123 | bellwether_dev |
| MongoDB | bellwether | bellwether123 | ecommerce_dev |
| ClickHouse | bellwether | bellwether123 | analytics_dev |
| Meilisearch | — | bellwether_master_key_123 | — |

> **⚠️ Security Warning**: These are development-only credentials. Never use in production.

## Database Schemas

Each service gets its own PostgreSQL database:
- `auth_db` — Authentication & authorization
- `users_db` — User profiles & settings
- `jobs_db` — Job lifecycle & scheduling
- `erp_db` — Financials, invoices, payroll
- `inventory_db` — Stock management
- `workflow_db` — PM boards, tasks, timelines
- `messages_db` — Chat history & channels
- `compliance_db` — COC documents & audits

## Service Connections

### PostgreSQL Connection String
```
postgresql://bellwether:bellwether123@localhost:5432/{service}_db
```

### MongoDB Connection String
```
mongodb://bellwether:bellwether123@localhost:27017/ecommerce_dev
```

### Redis Connection
```
redis://localhost:6379
```

### NATS Connection
```
nats://localhost:4222
```

### Meilisearch
```
http://localhost:7700
Authorization: Bearer bellwether_master_key_123
```

## Troubleshooting

### Port Conflicts
If ports are in use, modify the `ports` in `docker-compose.dev.yml`.

### Data Persistence
All data is persisted in Docker volumes. To reset:
```bash
pnpm infra:down
docker volume rm bellwether-swe_postgres_data bellwether-swe_mongodb_data ...
pnpm infra:up
```

### Service Health Checks
All services include health checks. Monitor with:
```bash
docker ps
pnpm infra:logs
```

## Production Infrastructure

For production, this stack deploys to AWS EC2 via Coolify OSS with:
- Traefik for ingress & TLS
- AWS RDS for managed databases
- AWS ElastiCache for Redis
- AWS S3/IPFS for file storage
- AWS SES for email
- AWS CloudWatch for monitoring

Production secrets managed via Infisical OSS.