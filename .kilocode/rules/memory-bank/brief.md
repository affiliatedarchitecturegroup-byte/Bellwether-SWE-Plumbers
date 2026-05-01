# Project Brief: Bellwether SWE Plumbers Web Application

## Purpose

Bellwether SWE Plumbers is a comprehensive SaaS platform for plumbing service management. The platform consists of 10+ microservices built with polyglot architecture (Go, TypeScript, Rust, Java, Elixir, Python) providing end-to-end plumbing business operations including job management, ecommerce, ERP, inventory, notifications, workflow, messaging, and AI-powered features.

## Target Users

- **Plumbing Technicians**: Mobile field workforce with job assignments and updates
- **Customers**: Homeowners/businesses booking services and tracking jobs
- **Administrators**: Office staff managing operations, scheduling, and business metrics
- **Management**: Executives monitoring business performance and financials

## Core Use Case

The platform provides comprehensive plumbing business management:

1. **Job Lifecycle**: From customer inquiry to completed work with full tracking
2. **Ecommerce**: Product catalog with 15K+ SKUs, online ordering, warehouse fulfillment
3. **ERP**: Financial management, invoicing, accounting, and business intelligence
4. **Inventory**: Multi-warehouse stock management with procurement and transfers
5. **Workflow**: Project management with Kanban boards and team collaboration
6. **AI Features**: Smart dispatch, quote generation, predictive maintenance, compliance
7. **Real-time Communication**: Team messaging and customer notifications

## Key Requirements

### Must Have

- Complete microservices architecture with 11 services
- PostgreSQL databases with proper schemas and migrations
- Kong API gateway with JWT authentication and rate limiting
- Docker containerization with health checks
- RESTful APIs with comprehensive validation
- State machine-based business logic
- Multi-channel notifications (email/SMS/push/in-app)
- Real-time messaging and workflow collaboration

### Nice to Have

- Blockchain integration for warranties and certifications
- AI-powered demand forecasting and staff optimization
- Mobile apps for field technicians and customers
- Advanced analytics and business intelligence
- Integration with third-party tools (QuickBooks, Xero, etc.)

## Success Metrics

- 150 iterations completed with fully functional SaaS platform
- All microservices operational with proper inter-service communication
- Production-ready code with comprehensive testing and documentation
- Scalable architecture supporting 1000+ concurrent users
- 99.9% uptime with proper monitoring and logging

## Constraints

- Polyglot architecture with specific technology choices per service
- CIDB grading compliance for South African construction industry
- B-BBEE Level 2 compliance for procurement advantages
- Secure handling of financial and personal customer data
- 24/7 service availability with emergency response capabilities
- Mobile-first design for field technicians
