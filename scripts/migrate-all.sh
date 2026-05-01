#!/bin/bash

# Bellwether SWE Platform Database Migration Script
# This script sets up all database schemas and initial data

set -e

echo "🚀 Starting Bellwether SWE Platform Database Migrations..."

# PostgreSQL migrations for all services
echo "📊 Setting up PostgreSQL databases..."

# Auth service
echo "  - Auth service..."
PGPASSWORD=bellwether123 psql -h localhost -U bellwether -d auth_db -f services/auth-service/migrations/001_create_users_table.sql

# User service
echo "  - User service..."
PGPASSWORD=bellwether123 psql -h localhost -U bellwether -d users_db -f services/user-service/migrations/001_create_users_table.sql

# Job service
echo "  - Job service..."
PGPASSWORD=bellwether123 psql -h localhost -U bellwether -d jobs_db -f services/job-service/migrations/001_create_jobs_tables.sql

# ERP service
echo "  - ERP service..."
PGPASSWORD=bellwether123 psql -h localhost -U bellwether -d erp_db -f services/erp-service/migrations/001_create_erp_tables.sql

# Inventory service
echo "  - Inventory service..."
PGPASSWORD=bellwether123 psql -h localhost -U bellwether -d inventory_db -f services/inventory-service/migrations/001_create_inventory_tables.sql

# Workflow service
echo "  - Workflow service..."
PGPASSWORD=bellwether123 psql -h localhost -U bellwether -d workflow_db -f services/workflow-service/migrations/001_create_workflow_tables.sql

# Messaging service
echo "  - Messaging service..."
PGPASSWORD=bellwether123 psql -h localhost -U bellwether -d messaging_db -f services/messaging-service/migrations/001_create_messaging_tables.sql

echo "✅ PostgreSQL migrations completed!"

# MongoDB setup for ecommerce
echo "🍃 Setting up MongoDB collections..."
mongosh --host localhost --port 27017 --username bellwether --password bellwether123 --authenticationDatabase admin ecommerce_dev services/ecommerce-service/mongo-init.js

echo "✅ MongoDB setup completed!"

# Redis setup
echo "🔴 Setting up Redis data structures..."
redis-cli -h localhost -p 6379 < infra/redis-init.sh

echo "✅ Redis setup completed!"

echo "🎉 All database migrations completed successfully!"
echo ""
echo "📋 Summary:"
echo "  - 7 PostgreSQL databases initialized with schemas"
echo "  - MongoDB ecommerce collections and indexes created"
echo "  - Redis data structures and queues set up"
echo ""
echo "🚀 Ready to start services with: pnpm infra:up && pnpm dev"