# ERP Service

Bellwether SWE Plumbers ERP microservice for financial management and operations.

## Overview

The ERP service handles enterprise resource planning functions including invoicing, payments, payroll, financial reporting, and operational management. Built with Java 21 and Spring Boot 3, it uses PostgreSQL for data persistence and provides RESTful APIs for financial operations.

## Architecture

- **Language**: Java 21
- **Framework**: Spring Boot 3.2
- **Database**: PostgreSQL (erp_db)
- **ORM**: Spring Data JPA/Hibernate
- **Validation**: Bean Validation (Jakarta)
- **Build Tool**: Maven

## Features

- Invoice management (create, update, track payments)
- Financial reporting and analytics
- Payroll processing
- Accounts receivable/payable
- Purchase order management
- Chart of accounts management
- Multi-currency support (ZAR primary)
- Tax calculations (15% VAT)
- Audit trails for financial transactions

## Core Entities

### Invoice Management
- Invoice creation and lifecycle
- Line items and pricing
- Payment tracking and status
- Customer billing integration

### Financial Ledger
- Chart of accounts
- General ledger entries
- Journal transactions
- Period-end processing

### Payroll
- Employee management
- Salary calculations
- Tax deductions
- Payslip generation

## API Endpoints

### Invoices

- `GET /api/v1/invoices` - List all invoices
- `POST /api/v1/invoices` - Create new invoice
- `GET /api/v1/invoices/:id` - Get invoice details
- `PUT /api/v1/invoices/:id` - Update invoice
- `DELETE /api/v1/invoices/:id` - Delete invoice

### Financial Reports (Planned)

- `GET /api/v1/reports/profit-loss` - P&L statement
- `GET /api/v1/reports/balance-sheet` - Balance sheet
- `GET /api/v1/reports/cash-flow` - Cash flow statement

### Payroll (Planned)

- `GET /api/v1/payroll/employees` - List employees
- `POST /api/v1/payroll/payslips` - Generate payslips

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `SERVER_PORT` | 8084 | Service port |
| `SPRING_DATASOURCE_URL` | jdbc:postgresql://localhost:5432/erp_db | PostgreSQL connection |
| `SPRING_DATASOURCE_USERNAME` | bellwether | Database user |
| `SPRING_DATASOURCE_PASSWORD` | bellwether123 | Database password |
| `LOGGING_LEVEL_COM_BELLWETHER` | INFO | Application logging level |

## Development

```bash
# Install dependencies
pnpm nx deps erp-service

# Run service
pnpm nx serve erp-service

# Run tests
pnpm nx test erp-service

# Build JAR
pnpm nx build erp-service
```

## Database Schema

### Invoices Table

```sql
CREATE TABLE invoices (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    invoice_number VARCHAR(50) UNIQUE NOT NULL,
    customer_id VARCHAR(255) NOT NULL,
    customer_name VARCHAR(255),
    status VARCHAR(20) NOT NULL,
    subtotal DECIMAL(10,2) NOT NULL,
    tax_amount DECIMAL(10,2) NOT NULL,
    total_amount DECIMAL(10,2) NOT NULL,
    notes TEXT,
    issued_at TIMESTAMP NOT NULL,
    due_at TIMESTAMP,
    paid_at TIMESTAMP,
    created_at TIMESTAMP NOT NULL,
    updated_at TIMESTAMP NOT NULL
);

CREATE TABLE invoice_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    invoice_id UUID NOT NULL REFERENCES invoices(id),
    description TEXT NOT NULL,
    sku VARCHAR(100),
    quantity INTEGER NOT NULL,
    unit_price DECIMAL(10,2) NOT NULL,
    total_price DECIMAL(10,2) NOT NULL,
    notes TEXT
);

-- Indexes
CREATE INDEX idx_invoices_customer_id ON invoices(customer_id);
CREATE INDEX idx_invoices_status ON invoices(status);
CREATE INDEX idx_invoices_issued_at ON invoices(issued_at);
CREATE INDEX idx_invoice_items_invoice_id ON invoice_items(invoice_id);
```

### Chart of Accounts (Planned)

```sql
CREATE TABLE accounts (
    id UUID PRIMARY KEY,
    code VARCHAR(20) UNIQUE NOT NULL,
    name VARCHAR(255) NOT NULL,
    type VARCHAR(50) NOT NULL,
    category VARCHAR(50),
    is_active BOOLEAN DEFAULT true
);

CREATE TABLE journal_entries (
    id UUID PRIMARY KEY,
    date DATE NOT NULL,
    description TEXT,
    reference VARCHAR(100),
    created_at TIMESTAMP DEFAULT NOW()
);

CREATE TABLE journal_lines (
    id UUID PRIMARY KEY,
    journal_entry_id UUID REFERENCES journal_entries(id),
    account_id UUID REFERENCES accounts(id),
    debit DECIMAL(12,2) DEFAULT 0,
    credit DECIMAL(12,2) DEFAULT 0,
    description TEXT
);
```

## API Examples

### Create Invoice

```json
POST /api/v1/invoices
{
  "customerId": "cust-123",
  "customerName": "ABC Construction",
  "subtotal": 1000.00,
  "taxAmount": 150.00,
  "totalAmount": 1150.00,
  "notes": "Monthly plumbing maintenance",
  "dueAt": "2026-05-15T00:00:00Z"
}
```

### Response

```json
{
  "id": "inv-550e8400-e29b-41d4-a716-446655440000",
  "invoiceNumber": "INV-1703123456789",
  "customerId": "cust-123",
  "customerName": "ABC Construction",
  "status": "DRAFT",
  "subtotal": 1000.00,
  "taxAmount": 150.00,
  "totalAmount": 1150.00,
  "notes": "Monthly plumbing maintenance",
  "issuedAt": "2026-04-30T22:15:00Z",
  "dueAt": "2026-05-15T00:00:00Z",
  "createdAt": "2026-04-30T22:15:00Z",
  "updatedAt": "2026-04-30T22:15:00Z"
}
```

## Business Rules

### Invoice Lifecycle
- **DRAFT**: Initial creation, editable
- **SENT**: Sent to customer, read-only
- **OVERDUE**: Past due date, triggers notifications
- **PAID**: Payment received, closed
- **CANCELLED**: Cancelled, archived

### Tax Calculations
- VAT rate: 15% (configurable)
- Applied to subtotal
- Rounded to 2 decimal places
- Compliant with SARS requirements

### Financial Periods
- Monthly reporting cycles
- Year-end adjustments
- Audit trail maintenance (7 years)

## Security Features

- Input validation with Bean Validation
- SQL injection prevention with JPA
- Transaction management
- Audit logging for financial changes
- Role-based access control (integrated with auth-service)

## Integration Points

- **auth-service**: User authentication and authorization
- **job-service**: Job completion triggers invoicing
- **ecommerce-service**: Order fulfillment creates invoices
- **user-service**: Customer data for billing
- **analytics-service**: Financial reporting data

## Future Enhancements

- Multi-company support
- Advanced financial reporting
- Budget management
- Expense tracking
- Integration with accounting software (Sage, Pastel)
- Electronic invoicing (e-Invoicing)
- Payment gateway integration
- Recurring invoice templates
- Advanced tax calculations (multiple rates)