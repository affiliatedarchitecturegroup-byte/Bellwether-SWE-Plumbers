use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{CreateInventoryRequest, InventoryResponse, StockMovementRequest, StockMovementResponse, UpdateInventoryRequest, MovementType, InventoryError};

pub async fn create_inventory(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateInventoryRequest>,
) -> Result<impl IntoResponse, InventoryError> {
    // Validate input
    payload.validate()?;

    let reserved = payload.reserved.unwrap_or(0);
    let available = payload.quantity - reserved;
    let low_stock_threshold = payload.low_stock_threshold.unwrap_or(5);
    let track_inventory = payload.track_inventory.unwrap_or(true);

    // Create inventory item
    let inventory = sqlx::query_as!(
        crate::models::ProductInventory,
        r#"
        INSERT INTO product_inventory (
            sku, product_name, quantity, reserved, available,
            low_stock_threshold, track_inventory, warehouse_location
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING
            id, sku, product_name, quantity, reserved, available,
            low_stock_threshold, track_inventory, warehouse_location,
            last_stocktake_at, created_at, updated_at
        "#,
        payload.sku,
        payload.product_name,
        payload.quantity,
        reserved,
        available,
        low_stock_threshold,
        track_inventory,
        payload.warehouse_location,
    )
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(InventoryResponse::from(inventory))))
}

pub async fn get_inventory(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, InventoryError> {
    let inventory = sqlx::query_as!(
        crate::models::ProductInventory,
        r#"
        SELECT
            id, sku, product_name, quantity, reserved, available,
            low_stock_threshold, track_inventory, warehouse_location,
            last_stocktake_at, created_at, updated_at
        FROM product_inventory
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or(InventoryError::NotFound)?;

    Ok(Json(InventoryResponse::from(inventory)))
}

pub async fn get_inventory_by_sku(
    State(pool): State<PgPool>,
    Path(sku): Path<String>,
) -> Result<impl IntoResponse, InventoryError> {
    let inventory = sqlx::query_as!(
        crate::models::ProductInventory,
        r#"
        SELECT
            id, sku, product_name, quantity, reserved, available,
            low_stock_threshold, track_inventory, warehouse_location,
            last_stocktake_at, created_at, updated_at
        FROM product_inventory
        WHERE sku = $1
        "#,
        sku
    )
    .fetch_optional(&pool)
    .await?
    .ok_or(InventoryError::NotFound)?;

    Ok(Json(InventoryResponse::from(inventory)))
}

pub async fn update_inventory(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateInventoryRequest>,
) -> Result<impl IntoResponse, InventoryError> {
    // Validate input
    payload.validate()?;

    // Build dynamic update query
    let mut updates = Vec::new();
    let mut values: Vec<String> = Vec::new();
    let mut param_count = 1;

    macro_rules! add_update {
        ($field:expr, $value:expr) => {
            if let Some(val) = $value {
                updates.push(format!("{} = ${}", $field, param_count));
                values.push(val.to_string());
                param_count += 1;
            }
        };
    }

    add_update!("product_name", &payload.product_name);

    if let Some(quantity) = payload.quantity {
        updates.push(format!("quantity = ${}", param_count));
        values.push(quantity.to_string());
        param_count += 1;

        // Recalculate available
        let reserved = payload.reserved.unwrap_or(0);
        let available = quantity - reserved;
        updates.push(format!("available = ${}", param_count));
        values.push(available.to_string());
        param_count += 1;
    }

    if let Some(reserved) = payload.reserved {
        updates.push(format!("reserved = ${}", param_count));
        values.push(reserved.to_string());
        param_count += 1;

        // Recalculate available if quantity wasn't updated
        if payload.quantity.is_none() {
            // Get current quantity
            let current = sqlx::query!("SELECT quantity FROM product_inventory WHERE id = $1", id)
                .fetch_one(&pool)
                .await?;
            let available = current.quantity - reserved;
            updates.push(format!("available = ${}", param_count));
            values.push(available.to_string());
            param_count += 1;
        }
    }

    add_update!("low_stock_threshold", &payload.low_stock_threshold.map(|v| v.to_string()));
    add_update!("track_inventory", &payload.track_inventory.map(|v| v.to_string()));
    add_update!("warehouse_location", &payload.warehouse_location);

    if updates.is_empty() {
        return Err(InventoryError::Validation(validator::ValidationErrors::new()));
    }

    updates.push("updated_at = NOW()".to_string());
    values.push(id.to_string());

    let query = format!(
        "UPDATE product_inventory SET {} WHERE id = ${} RETURNING id, sku, product_name, quantity, reserved, available, low_stock_threshold, track_inventory, warehouse_location, last_stocktake_at, created_at, updated_at",
        updates.join(", "),
        param_count
    );

    let inventory = sqlx::query_as::<_, crate::models::ProductInventory>(&query)
        .bind_all(values)
        .fetch_optional(&pool)
        .await?
        .ok_or(InventoryError::NotFound)?;

    Ok(Json(InventoryResponse::from(inventory)))
}

pub async fn delete_inventory(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, InventoryError> {
    let result = sqlx::query!("DELETE FROM product_inventory WHERE id = $1", id)
        .execute(&pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(InventoryError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_inventory(
    State(pool): State<PgPool>,
) -> Result<impl IntoResponse, InventoryError> {
    let inventory_items = sqlx::query_as!(
        crate::models::ProductInventory,
        r#"
        SELECT
            id, sku, product_name, quantity, reserved, available,
            low_stock_threshold, track_inventory, warehouse_location,
            last_stocktake_at, created_at, updated_at
        FROM product_inventory
        ORDER BY sku
        "#,
    )
    .fetch_all(&pool)
    .await?;

    let responses: Vec<InventoryResponse> = inventory_items.into_iter()
        .map(InventoryResponse::from)
        .collect();

    Ok(Json(responses))
}

pub async fn create_stock_movement(
    State(pool): State<PgPool>,
    Json(payload): Json<StockMovementRequest>,
) -> Result<impl IntoResponse, InventoryError> {
    // Validate input
    payload.validate()?;

    // Parse movement type
    let movement_type = match payload.movement_type.to_lowercase().as_str() {
        "receive" => MovementType::Receive,
        "pick" => MovementType::Pick,
        "transfer" => MovementType::Transfer,
        "adjust" => MovementType::Adjust,
        "return" => MovementType::Return,
        "damage" => MovementType::Damage,
        _ => return Err(InventoryError::InvalidMovementType(payload.movement_type)),
    };

    // Create movement record
    let movement = sqlx::query_as!(
        crate::models::StockMovement,
        r#"
        INSERT INTO stock_movements (
            sku, movement_type, quantity, from_location, to_location,
            reference_id, reference_type, notes, performed_by
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING
            id, sku, movement_type as "movement_type: _", quantity,
            from_location, to_location, reference_id, reference_type,
            notes, performed_by, created_at
        "#,
        payload.sku,
        movement_type as MovementType,
        payload.quantity,
        payload.from_location,
        payload.to_location,
        payload.reference_id,
        payload.reference_type,
        payload.notes,
        payload.performed_by,
    )
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(StockMovementResponse::from(movement))))
}

pub async fn get_stock_movements(
    State(pool): State<PgPool>,
    Path(sku): Path<String>,
) -> Result<impl IntoResponse, InventoryError> {
    let movements = sqlx::query_as!(
        crate::models::StockMovement,
        r#"
        SELECT
            id, sku, movement_type as "movement_type: _", quantity,
            from_location, to_location, reference_id, reference_type,
            notes, performed_by, created_at
        FROM stock_movements
        WHERE sku = $1
        ORDER BY created_at DESC
        "#,
        sku
    )
    .fetch_all(&pool)
    .await?;

    let responses: Vec<StockMovementResponse> = movements.into_iter()
        .map(StockMovementResponse::from)
        .collect();

    Ok(Json(responses))
}