-- Bellwether SWE Plumbers - Development Database Initialization
-- This script creates separate databases for each service

-- Auth service database
CREATE DATABASE auth_db;
GRANT ALL PRIVILEGES ON DATABASE auth_db TO bellwether;

-- User service database
CREATE DATABASE users_db;
GRANT ALL PRIVILEGES ON DATABASE users_db TO bellwether;

-- Job service database
CREATE DATABASE jobs_db;
GRANT ALL PRIVILEGES ON DATABASE jobs_db TO bellwether;

-- ERP service database
CREATE DATABASE erp_db;
GRANT ALL PRIVILEGES ON DATABASE erp_db TO bellwether;

-- Inventory service database
CREATE DATABASE inventory_db;
GRANT ALL PRIVILEGES ON DATABASE inventory_db TO bellwether;

-- Workflow service database
CREATE DATABASE workflow_db;
GRANT ALL PRIVILEGES ON DATABASE workflow_db TO bellwether;

-- Messaging service database
CREATE DATABASE messages_db;
GRANT ALL PRIVILEGES ON DATABASE messages_db TO bellwether;

-- Compliance service database
CREATE DATABASE compliance_db;
GRANT ALL PRIVILEGES ON DATABASE compliance_db TO bellwether;

-- Analytics service database (ClickHouse handles this separately)
-- Search service database (Meilisearch handles this separately)
-- Media service database (IPFS handles this separately)

-- Grant permissions for the bellwether user
GRANT ALL ON SCHEMA public TO bellwether;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON TABLES TO bellwether;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT ALL ON SEQUENCES TO bellwether;