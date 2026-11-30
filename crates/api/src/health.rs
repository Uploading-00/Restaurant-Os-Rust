//! Liveness endpoint that also probes the database.

use actix_web::{Responder, Result, web};
use diesel::sql_query;
use diesel_async::RunQueryDsl;
use ros_db::DbPool;
use serde::Serialize;

use crate::error::ApiError;

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub db: &'static str,
}

pub async fn health_handler(pool: web::Data<DbPool>) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    sql_query("SELECT 1")
        .execute(&mut connection)
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;

    Ok(web::Json(HealthResponse {
        status: "ok",
        db: "up",
    }))
}
