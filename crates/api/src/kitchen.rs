//! Kitchen queue endpoints.

use actix_web::{Responder, Result, web};
use ros_db::DbPool;
use ros_db::repositories::kitchen as repo;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth_guard::KitchenManage;
use crate::error::ApiError;

#[derive(Debug, Deserialize)]
pub struct QueueQuery {
    pub station: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct QueueResponse {
    pub id: String,
    pub order_id: String,
    pub status: String,
}

pub async fn queue(
    pool: web::Data<DbPool>,
    guard: KitchenManage,
    query: web::Query<QueueQuery>,
) -> Result<impl Responder> {
    let station = query.station.as_deref().unwrap_or("main");
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::list_queue(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        station,
    )
    .await
    .map_err(ApiError::from)?;
    let response: Vec<QueueResponse> = rows
        .into_iter()
        .map(|row| QueueResponse {
            id: row.id.to_string(),
            order_id: row.order_id.to_string(),
            status: row.status,
        })
        .collect();
    Ok(web::Json(response))
}

async fn move_status(
    pool: web::Data<DbPool>,
    guard: KitchenManage,
    queue_id: String,
    forward: bool,
) -> Result<impl Responder> {
    let queue_id =
        Uuid::parse_str(&queue_id).map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let status = if forward {
        repo::fire(
            &mut connection,
            guard.0.restaurant_id,
            guard.0.branch_id,
            guard.0.user_id,
            queue_id,
        )
        .await
        .map_err(ApiError::from)?
    } else {
        repo::complete(
            &mut connection,
            guard.0.restaurant_id,
            guard.0.branch_id,
            guard.0.user_id,
            queue_id,
        )
        .await
        .map_err(ApiError::from)?
    };
    Ok(web::Json(serde_json::json!({
        "id": queue_id.to_string(),
        "status": status,
    })))
}

pub async fn fire(
    pool: web::Data<DbPool>,
    guard: KitchenManage,
    path: web::Path<String>,
) -> Result<impl Responder> {
    move_status(pool, guard, path.into_inner(), true).await
}

pub async fn complete(
    pool: web::Data<DbPool>,
    guard: KitchenManage,
    path: web::Path<String>,
) -> Result<impl Responder> {
    move_status(pool, guard, path.into_inner(), false).await
}
