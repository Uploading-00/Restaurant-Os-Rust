//! P3.2 order operations: split, void, refund, reprint and complete.

use actix_web::{Responder, Result, web};
use ros_db::DbPool;
use ros_db::repositories::orders_ops as repo;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth_guard::{OrdersCreate, OrdersRefund, OrdersReprint, OrdersVoid};
use crate::error::ApiError;

#[derive(Debug, Deserialize)]
pub struct SplitLineRequest {
    #[serde(alias = "lineId")]
    pub line_id: Option<String>,
    #[serde(alias = "itemId")]
    pub item_id: Option<String>,
    pub quantity: i32,
}

#[derive(Debug, Deserialize)]
pub struct SplitOrderRequest {
    #[serde(default)]
    pub lines: Vec<SplitLineRequest>,
}

#[derive(Debug, Deserialize)]
pub struct ReasonRequest {
    pub reason: Option<String>,
}

pub async fn split_order(
    pool: web::Data<DbPool>,
    guard: OrdersCreate,
    path: web::Path<String>,
    body: web::Json<SplitOrderRequest>,
) -> Result<impl Responder> {
    let order_id =
        Uuid::parse_str(&path).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut splits = Vec::with_capacity(body.lines.len());
    for line in &body.lines {
        let line_id = line
            .line_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|error| ApiError::BadRequest(error.to_string()))?;
        let item_id = line
            .item_id
            .as_deref()
            .map(Uuid::parse_str)
            .transpose()
            .map_err(|error| ApiError::BadRequest(error.to_string()))?;
        if line_id.is_none() && item_id.is_none() {
            return Err(
                ApiError::BadRequest("split line requires lineId or itemId".to_owned()).into(),
            );
        }
        splits.push(repo::SplitLine {
            line_id,
            item_id,
            quantity: line.quantity,
        });
    }
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let result = repo::split_order(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        order_id,
        splits,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(serde_json::json!({
        "originalId": result.original_id.to_string(),
        "splitOrderId": result.split_order_id.to_string(),
        "originalStatus": result.original_status,
    })))
}

pub async fn void_order(
    pool: web::Data<DbPool>,
    guard: OrdersVoid,
    path: web::Path<String>,
    body: web::Json<ReasonRequest>,
) -> Result<impl Responder> {
    let order_id =
        Uuid::parse_str(&path).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let status = repo::void_order(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        order_id,
        body.reason.clone(),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(serde_json::json!({
        "id": order_id.to_string(),
        "status": status,
    })))
}

pub async fn refund_order(
    pool: web::Data<DbPool>,
    guard: OrdersRefund,
    path: web::Path<String>,
    body: web::Json<ReasonRequest>,
) -> Result<impl Responder> {
    let order_id =
        Uuid::parse_str(&path).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let status = repo::refund_order(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        order_id,
        body.reason.clone(),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(serde_json::json!({
        "id": order_id.to_string(),
        "status": status,
    })))
}

pub async fn reprint_order(
    pool: web::Data<DbPool>,
    guard: OrdersReprint,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let order_id =
        Uuid::parse_str(&path).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    repo::reprint_order(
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
        "reprinted": true,
        "status": "reprinted",
    })))
}

pub async fn complete_order(
    pool: web::Data<DbPool>,
    guard: OrdersCreate,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let order_id =
        Uuid::parse_str(&path).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let status = repo::complete_order(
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
