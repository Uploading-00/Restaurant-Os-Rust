//! Order creation and submission.

use actix_web::{Responder, Result, http::StatusCode, web};
use ros_db::DbPool;
use ros_db::repositories::orders as repo;
use ros_db::repositories::orders::{NewOrder, PricedLine};
use ros_domain::pricing::{OrderLine, price_line, price_order};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::auth_guard::{OrdersCreate, OrdersRead};
use crate::error::ApiError;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrderRequest {
    #[serde(alias = "idempotencyKey")]
    pub idempotency_key: Option<String>,
    #[validate(length(min = 1))]
    pub lines: Vec<OrderLineRequest>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct OrderLineRequest {
    #[serde(alias = "itemId")]
    pub item_id: String,
    pub quantity: i32,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: String,
    pub status: String,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct QuoteOrderRequest {
    #[validate(length(min = 1))]
    pub lines: Vec<OrderLineRequest>,
}

pub async fn create_order(
    pool: web::Data<DbPool>,
    guard: OrdersCreate,
    body: web::Json<CreateOrderRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;

    let idempotency_key = body
        .idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty());
    if let Some(key) = idempotency_key
        && let Some(existing) = repo::find_order_by_idempotency_key(
            &mut connection,
            guard.0.restaurant_id,
            guard.0.branch_id,
            key,
        )
        .await
        .map_err(ApiError::from)?
    {
        return Ok(web::Json(OrderResponse {
            id: existing.id.to_string(),
            status: existing.status,
            subtotal_cents: existing.subtotal_cents,
            tax_cents: existing.tax_cents,
            total_cents: existing.total_cents,
        })
        .customize()
        .with_status(StatusCode::OK));
    }

    let tax_rate_bps = repo::tax_rate_bps(&mut connection, guard.0.restaurant_id)
        .await
        .map_err(ApiError::from)?;
    let mut priced_lines = Vec::with_capacity(body.lines.len());
    let mut domain_lines = Vec::with_capacity(body.lines.len());

    for line in &body.lines {
        let item_id = Uuid::parse_str(&line.item_id)
            .map_err(|error| ApiError::BadRequest(error.to_string()))?;
        let snapshot = repo::item_snapshot(
            &mut connection,
            guard.0.restaurant_id,
            guard.0.branch_id,
            item_id,
        )
        .await
        .map_err(ApiError::from)?
        .ok_or(ApiError::NotFound)?;
        let priced = price_line(snapshot.1, line.quantity, tax_rate_bps)
            .map_err(|error| ApiError::BadRequest(error.to_string()))?;
        priced_lines.push(PricedLine {
            item_id,
            name_snapshot: snapshot.0,
            unit_price_cents: snapshot.1,
            quantity: line.quantity,
            line_total_cents: priced.subtotal.cents(),
        });
        domain_lines.push(OrderLine::with_tax_rate(
            snapshot.1,
            line.quantity,
            tax_rate_bps,
        ));
    }

    let totals =
        price_order(&domain_lines).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let created = repo::create_order(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        NewOrder {
            lines: priced_lines,
            subtotal_cents: totals.subtotal.cents(),
            tax_cents: totals.tax.cents(),
            total_cents: totals.total.cents(),
            tax_rate_bps,
            idempotency_key: idempotency_key.map(str::to_owned),
        },
    )
    .await
    .map_err(ApiError::from)?;

    Ok(web::Json(OrderResponse {
        id: created.id.to_string(),
        status: created.status,
        subtotal_cents: created.subtotal_cents,
        tax_cents: created.tax_cents,
        total_cents: created.total_cents,
    })
    .customize()
    .with_status(StatusCode::CREATED))
}

pub async fn quote_order(
    pool: web::Data<DbPool>,
    guard: OrdersRead,
    body: web::Json<QuoteOrderRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let tax_rate_bps = repo::tax_rate_bps(&mut connection, guard.0.restaurant_id)
        .await
        .map_err(ApiError::from)?;
    let mut domain_lines = Vec::with_capacity(body.lines.len());
    for line in &body.lines {
        let item_id = Uuid::parse_str(&line.item_id)
            .map_err(|error| ApiError::BadRequest(error.to_string()))?;
        let snapshot = repo::item_snapshot(
            &mut connection,
            guard.0.restaurant_id,
            guard.0.branch_id,
            item_id,
        )
        .await
        .map_err(ApiError::from)?
        .ok_or(ApiError::NotFound)?;
        domain_lines.push(OrderLine::with_tax_rate(
            snapshot.1,
            line.quantity,
            tax_rate_bps,
        ));
    }
    let totals =
        price_order(&domain_lines).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    Ok(web::Json(OrderResponse {
        id: String::new(),
        status: "quote".to_owned(),
        subtotal_cents: totals.subtotal.cents(),
        tax_cents: totals.tax.cents(),
        total_cents: totals.total.cents(),
    }))
}

pub async fn list_orders(pool: web::Data<DbPool>, guard: OrdersRead) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::list_orders(&mut connection, guard.0.restaurant_id, guard.0.branch_id)
        .await
        .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter()
            .map(|order| OrderResponse {
                id: order.id.to_string(),
                status: order.status,
                subtotal_cents: order.subtotal_cents,
                tax_cents: order.tax_cents,
                total_cents: order.total_cents,
            })
            .collect::<Vec<_>>(),
    ))
}

pub async fn submit_order(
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
    repo::submit_order(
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
        "status": ros_domain::order_state::OrderState::Submitted.as_str(),
    })))
}

pub async fn get_order(
    pool: web::Data<DbPool>,
    guard: OrdersRead,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let order_id =
        Uuid::parse_str(&path).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let order = repo::find_order(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        order_id,
    )
    .await
    .map_err(ApiError::from)?
    .ok_or(ApiError::NotFound)?;
    Ok(web::Json(OrderResponse {
        id: order.id.to_string(),
        status: order.status,
        subtotal_cents: order.subtotal_cents,
        tax_cents: order.tax_cents,
        total_cents: order.total_cents,
    }))
}
