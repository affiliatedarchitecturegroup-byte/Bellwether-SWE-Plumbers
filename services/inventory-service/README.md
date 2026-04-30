# Inventory Service

Bellwether SWE Plumbers inventory management microservice.

## Overview

The inventory service handles stock management, warehouse operations, and inventory tracking across the supply chain. Built with Rust and Axum, it uses PostgreSQL for data persistence and provides RESTful APIs for inventory operations.

## Architecture

- **Language**: Rust 1.78+
- **Framework**: Axum (async web framework)
- **Database**: PostgreSQL (inventory_db)
- **ORM**: SQLx (async SQL toolkit)
- **Validation**: Validator crate
- **Logging**: Tracing

## Features

- Product inventory tracking with SKU-based management
- Stock levels: quantity, reserved, available
- Warehouse bin location management
- Stock movements: receive, pick, transfer, adjust, return, damage
- Low stock threshold alerts
- Stocktake and cycle count support
- Van inventory for field technicians
- Audit trail for all movements

## Core Entities

### Product Inventory
- SKU-based stock tracking
- Quantity, reserved, and available calculations
- Low stock threshold monitoring
- Warehouse location assignment

### Stock Movements
- Movement types: Receive, Pick, Transfer, Adjust, Return, Damage
- Reference linking (jobs, orders, etc.)
- User audit trail
- Location tracking (from/to)

## API Endpoints

### Inventory Management

- `GET /api/v1/inventory` - List all inventory items
- `POST /api/v1/inventory` - Create new inventory item
- `GET /api/v1/inventory/:id` - Get inventory by ID
- `GET /api/v1/inventory/sku/:sku` - Get inventory by SKU
- `PUT /api/v1/inventory/:id` - Update inventory
- `DELETE /api/v1/inventory/:id` - Delete inventory

### Stock Movements

- `POST /api/v1/inventory/movements` - Record stock movement
- `GET /api/v1/inventory/movements/:sku` - Get movements for SKU

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | 8085 | Service port |
| `DATABASE_URL` | postgres://bellwether:bellwether123@localhost:5432/inventory_db | PostgreSQL connection |
| `RUST_ENV` | development | Environment (development/production) |
| `RUST_LOG` | inventory_service=debug,tower_http=debug | Logging level |

## Development

```bash
# Install dependencies
pnpm nx deps inventory-service

# Run service
pnpm nx serve inventory-service

# Run tests
pnpm nx test inventory-service

# Lint code
pnpm nx lint inventory-service
```

## Database Schema

```sql
-- Product inventory table
CREATE TYPE movement_type AS ENUM (
    'RECEIVE', 'PICK', 'TRANSFER', 'ADJUST', 'RETURN', 'DAMAGE'
);

CREATE TABLE product_inventory (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sku VARCHAR(100) NOT NULL UNIQUE,
    product_name VARCHAR(200) NOT NULL,
    quantity INTEGER NOT NULL DEFAULT 0,
    reserved INTEGER NOT NULL DEFAULT 0,
    available INTEGER NOT NULL DEFAULT 0,
    low_stock_threshold INTEGER NOT NULL DEFAULT 5,
    track_inventory BOOLEAN NOT NULL DEFAULT true,
    warehouse_location VARCHAR(100),
    last_stocktake_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Stock movements table
CREATE TABLE stock_movements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    sku VARCHAR(100) NOT NULL,
    movement_type movement_type NOT NULL,
    quantity INTEGER NOT NULL,
    from_location VARCHAR(100),
    to_location VARCHAR(100),
    reference_id VARCHAR(100), -- Job ID, Order ID, etc.
    reference_type VARCHAR(50), -- 'job', 'order', etc.
    notes TEXT,
    performed_by UUID NOT NULL, -- User ID
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_product_inventory_sku ON product_inventory(sku);
CREATE INDEX idx_product_inventory_available ON product_inventory(available);
CREATE INDEX idx_product_inventory_location ON product_inventory(warehouse_location);
CREATE INDEX idx_stock_movements_sku ON stock_movements(sku);
CREATE INDEX idx_stock_movements_reference ON stock_movements(reference_id, reference_type);
CREATE INDEX idx_stock_movements_performed_by ON stock_movements(performed_by);
CREATE INDEX idx_stock_movements_created_at ON stock_movements(created_at);
```

## API Examples

### Create Inventory Item

```json
POST /api/v1/inventory
{
  "sku": "BSP-PVC-PIPE-20MM",
  "productName": "PVC Pressure Pipe 20mm",
  "quantity": 150,
  "reserved": 5,
  "lowStockThreshold": 10,
  "warehouseLocation": "Aisle-3-Bin-12"
}
```

### Response

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "sku": "BSP-PVC-PIPE-20MM",
  "productName": "PVC Pressure Pipe 20mm",
  "quantity": 150,
  "reserved": 5,
  "available": 145,
  "lowStockThreshold": 10,
  "trackInventory": true,
  "warehouseLocation": "Aisle-3-Bin-12",
  "createdAt": "2026-04-30T22:30:00Z",
  "updatedAt": "2026-04-30T22:30:00Z"
}
```

### Record Stock Movement

```json
POST /api/v1/inventory/movements
{
  "sku": "BSP-PVC-PIPE-20MM",
  "movementType": "pick",
  "quantity": 3,
  "fromLocation": "Aisle-3-Bin-12",
  "toLocation": "Van-TECH-001",
  "referenceId": "job-12345",
  "referenceType": "job",
  "notes": "Picked for kitchen plumbing job",
  "performedBy": "550e8400-e29b-41d4-a716-446655440001"
}
```

## Stock Calculations

### Available Stock
```
available = quantity - reserved
```

### Stock Movement Effects
- **RECEIVE**: +quantity (inbound delivery)
- **PICK**: -quantity (for jobs/orders)
- **TRANSFER**: Move between locations (no quantity change)
- **ADJUST**: Manual quantity correction
- **RETURN**: +quantity (returned from field)
- **DAMAGE**: -quantity (write-off)

## Business Rules

### Low Stock Alerts
- Alert when `available <= lowStockThreshold`
- Configurable per SKU
- Integration with notification service

### Stock Reservations
- Reserved stock cannot be picked for other jobs
- Released when job completed or cancelled
- Prevents overselling

### Location Management
- Warehouse bin locations (Aisle-Bay-Level format)
- Van inventory tracking by technician
- Transfer movements between locations

## Integration Points

- **job-service**: Stock picking for jobs, movement references
- **ecommerce-service**: Stock checking for orders, reservations
- **notification-service**: Low stock alerts, movement notifications
- **user-service**: User context for movements (performed_by)

## Future Enhancements

- Barcode scanning integration
- Automated reorder point calculations
- Advanced reporting and analytics
- Mobile app for warehouse operations
- Integration with IoT sensors for real-time tracking
- Predictive stock level forecasting
- Multi-warehouse support
- Batch stock operations