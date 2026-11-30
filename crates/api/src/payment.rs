//! Payment endpoint.

use actix_web::{Responder, Result, web};
use ros_db::DbPool;
use ros_db::repositories::ledger::pay_order;
use uuid::Uuid;

use crate::auth_guard::PaymentsCreate;
use crate::error::ApiError;

pub async fn pay(
    pool: web::Data<DbPool>,
    guard: PaymentsCreate,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let order_id =
        Uuid::parse_str(&path).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let status = pay_order(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        order_id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(serde_json::json!({
        "id": order_id.to_string(),
        "status": status,
    })))
}
