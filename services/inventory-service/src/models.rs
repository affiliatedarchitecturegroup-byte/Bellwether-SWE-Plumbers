use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProductInventory {
    pub id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub quantity: i32,
    pub reserved: i32,
    pub available: i32,
    pub low_stock_threshold: i32,
    pub track_inventory: bool,
    pub warehouse_location: Option<String>,
    pub last_stocktake_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "movement_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MovementType {
    Receive,
    Pick,
    Transfer,
    Adjust,
    Return,
    Damage,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct StockMovement {
    pub id: Uuid,
    pub sku: String,
    pub movement_type: MovementType,
    pub quantity: i32,
    pub from_location: Option<String>,
    pub to_location: Option<String>,
    pub reference_id: Option<String>, // Job ID, Order ID, etc.
    pub reference_type: Option<String>,
    pub notes: Option<String>,
    pub performed_by: Uuid, // User ID
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateInventoryRequest {
    #[validate(length(min = 1, max = 100))]
    pub sku: String,
    #[validate(length(min = 1, max = 200))]
    pub product_name: String,
    #[validate(range(min = 0))]
    pub quantity: i32,
    #[validate(range(min = 0))]
    pub reserved: Option<i32>,
    #[validate(range(min = 0))]
    pub low_stock_threshold: Option<i32>,
    pub track_inventory: Option<bool>,
    pub warehouse_location: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateInventoryRequest {
    #[validate(length(min = 1, max = 200))]
    pub product_name: Option<String>,
    #[validate(range(min = 0))]
    pub quantity: Option<i32>,
    #[validate(range(min = 0))]
    pub reserved: Option<i32>,
    #[validate(range(min = 0))]
    pub low_stock_threshold: Option<i32>,
    pub track_inventory: Option<bool>,
    pub warehouse_location: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct StockMovementRequest {
    #[validate(length(min = 1, max = 100))]
    pub sku: String,
    pub movement_type: String,
    #[validate(range(min = 1))]
    pub quantity: i32,
    pub from_location: Option<String>,
    pub to_location: Option<String>,
    pub reference_id: Option<String>,
    pub reference_type: Option<String>,
    #[validate(length(max = 500))]
    pub notes: Option<String>,
    pub performed_by: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryResponse {
    pub id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub quantity: i32,
    pub reserved: i32,
    pub available: i32,
    pub low_stock_threshold: i32,
    pub track_inventory: bool,
    pub warehouse_location: Option<String>,
    pub last_stocktake_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockMovementResponse {
    pub id: Uuid,
    pub sku: String,
    pub movement_type: MovementType,
    pub quantity: i32,
    pub from_location: Option<String>,
    pub to_location: Option<String>,
    pub reference_id: Option<String>,
    pub reference_type: Option<String>,
    pub notes: Option<String>,
    pub performed_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, thiserror::Error)]
pub enum InventoryError {
    #[error("Inventory item not found")]
    NotFound,
    #[error("Insufficient stock: requested {requested}, available {available}")]
    InsufficientStock { requested: i32, available: i32 },
    #[error("Invalid movement type: {0}")]
    InvalidMovementType(String),
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Validation error: {0}")]
    Validation(#[from] validator::ValidationErrors),
    #[error("Invalid UUID: {0}")]
    InvalidUuid(#[from] uuid::Error),
}