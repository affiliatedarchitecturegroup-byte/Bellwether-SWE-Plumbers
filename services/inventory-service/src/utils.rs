use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::models::InventoryError;

// Convert InventoryError to HTTP response
impl IntoResponse for InventoryError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            InventoryError::NotFound => (StatusCode::NOT_FOUND, "Inventory item not found"),
            InventoryError::InsufficientStock { .. } => (StatusCode::BAD_REQUEST, "Insufficient stock"),
            InventoryError::InvalidMovementType(_) => (StatusCode::BAD_REQUEST, "Invalid movement type"),
            InventoryError::InvalidUuid(_) => (StatusCode::BAD_REQUEST, "Invalid UUID"),
            InventoryError::Validation(_) => (StatusCode::BAD_REQUEST, "Validation error"),
            InventoryError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Database error"),
        };

        let body = Json(json!({
            "error": error_message,
            "code": status.as_u16()
        }));

        (status, body).into_response()
    }
}

// Implement From traits for response conversion
impl From<crate::models::ProductInventory> for crate::models::InventoryResponse {
    fn from(inventory: crate::models::ProductInventory) -> Self {
        crate::models::InventoryResponse {
            id: inventory.id,
            sku: inventory.sku,
            product_name: inventory.product_name,
            quantity: inventory.quantity,
            reserved: inventory.reserved,
            available: inventory.available,
            low_stock_threshold: inventory.low_stock_threshold,
            track_inventory: inventory.track_inventory,
            warehouse_location: inventory.warehouse_location,
            last_stocktake_at: inventory.last_stocktake_at,
            created_at: inventory.created_at,
            updated_at: inventory.updated_at,
        }
    }
}

impl From<crate::models::StockMovement> for crate::models::StockMovementResponse {
    fn from(movement: crate::models::StockMovement) -> Self {
        crate::models::StockMovementResponse {
            id: movement.id,
            sku: movement.sku,
            movement_type: movement.movement_type,
            quantity: movement.quantity,
            from_location: movement.from_location,
            to_location: movement.to_location,
            reference_id: movement.reference_id,
            reference_type: movement.reference_type,
            notes: movement.notes,
            performed_by: movement.performed_by,
            created_at: movement.created_at,
        }
    }
}