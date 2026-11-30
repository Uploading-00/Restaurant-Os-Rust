//! Users and roles endpoints.

use actix_web::{Responder, Result, http::StatusCode, web};
use argon2::{Argon2, PasswordHasher};
use ros_db::DbPool;
use ros_db::repositories::users as repo;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::auth_guard::{RolesWrite, UsersWrite};
use crate::error::ApiError;

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub email: Option<String>,
    #[serde(rename = "isActive")]
    pub is_active: bool,
    #[serde(rename = "roleKeys")]
    pub role_keys: Vec<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct RoleResponse {
    pub key: String,
    pub permissions: Vec<String>,
    #[serde(rename = "isSystem")]
    pub is_system: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateUserRequest {
    #[validate(length(min = 1, max = 120))]
    pub display_name: Option<String>,
    #[serde(rename = "displayName")]
    pub display_name_camel: Option<String>,
    pub email: Option<String>,
    pub password: Option<String>,
    pub pin: Option<String>,
    #[serde(rename = "roleKeys")]
    pub role_keys: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateUserRequest {
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    pub email: Option<Option<String>>,
    #[serde(rename = "isActive")]
    pub is_active: Option<bool>,
    #[serde(rename = "roleKeys")]
    pub role_keys: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PinResetRequest {
    #[validate(length(min = 4, max = 8))]
    pub pin: String,
}

fn to_response(row: repo::UserRow) -> UserResponse {
    UserResponse {
        id: row.id.to_string(),
        display_name: row.display_name,
        email: row.email,
        is_active: row.is_active,
        role_keys: row.role_keys,
        created_at: row.created_at.to_rfc3339(),
        updated_at: row.updated_at.to_rfc3339(),
    }
}

pub async fn list_users(pool: web::Data<DbPool>, guard: UsersWrite) -> Result<impl Responder> {
    let mut conn = pool
        .get()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let rows = repo::list_users(&mut conn, guard.0.restaurant_id)
        .await
        .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter().map(to_response).collect::<Vec<_>>(),
    ))
}

pub async fn list_roles(pool: web::Data<DbPool>, _guard: RolesWrite) -> Result<impl Responder> {
    let mut conn = pool
        .get()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let rows = repo::list_roles(&mut conn).await.map_err(ApiError::from)?;
    let out = rows
        .into_iter()
        .map(|(key, permissions)| RoleResponse {
            key,
            permissions,
            is_system: true,
        })
        .collect::<Vec<_>>();
    Ok(web::Json(out))
}

pub async fn create_user(
    pool: web::Data<DbPool>,
    guard: UsersWrite,
    body: web::Json<CreateUserRequest>,
) -> Result<impl Responder> {
    let display_name = body
        .display_name_camel
        .clone()
        .or_else(|| body.display_name.clone())
        .ok_or_else(|| ApiError::BadRequest("displayName required".to_owned()))?;
    let role_keys = body
        .role_keys
        .clone()
        .unwrap_or_else(|| vec!["cashier".to_owned()]);
    let pin_hash = if let Some(pin) = body.pin.as_deref() {
        if !pin.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ApiError::BadRequest("pin must be digits".to_owned()).into());
        }
        Some(
            Argon2::default()
                .hash_password(pin.as_bytes())
                .map_err(|e| ApiError::Internal(e.to_string()))?
                .to_string(),
        )
    } else {
        None
    };
    let password_hash = if let Some(password) = body.password.as_deref() {
        Some(
            Argon2::default()
                .hash_password(password.as_bytes())
                .map_err(|e| ApiError::Internal(e.to_string()))?
                .to_string(),
        )
    } else {
        None
    };
    let mut conn = pool
        .get()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let row = repo::create_user(
        &mut conn,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        repo::NewUser {
            display_name,
            email: body.email.clone(),
            pin_hash,
            password_hash,
            role_keys,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(to_response(row))
        .customize()
        .with_status(StatusCode::CREATED))
}

pub async fn update_user(
    pool: web::Data<DbPool>,
    guard: UsersWrite,
    path: web::Path<String>,
    body: web::Json<UpdateUserRequest>,
) -> Result<impl Responder> {
    let user_id = Uuid::parse_str(&path).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let mut conn = pool
        .get()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let row = repo::update_user(
        &mut conn,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        user_id,
        repo::UpdateUser {
            display_name: body.display_name.clone(),
            email: body.email.clone(),
            is_active: body.is_active,
            role_keys: body.role_keys.clone(),
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(to_response(row)))
}

pub async fn reset_pin(
    pool: web::Data<DbPool>,
    guard: UsersWrite,
    path: web::Path<String>,
    body: web::Json<PinResetRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|e| ApiError::BadRequest(e.to_string()))?;
    if !body.pin.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ApiError::BadRequest("pin must be digits".to_owned()).into());
    }
    let user_id = Uuid::parse_str(&path).map_err(|e| ApiError::BadRequest(e.to_string()))?;
    let pin_hash = Argon2::default()
        .hash_password(body.pin.as_bytes())
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .to_string();
    let mut conn = pool
        .get()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    repo::reset_pin(
        &mut conn,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        user_id,
        &pin_hash,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(serde_json::json!({ "ok": true })))
}
