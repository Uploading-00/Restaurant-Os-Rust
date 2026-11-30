//! One-time restaurant provisioning.

use actix_web::{Responder, Result, http::StatusCode, web};
use argon2::{Argon2, PasswordHasher};
use ros_db::DbPool;
use ros_db::repositories::identity::{SetupParams, setup};
use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::error::ApiError;

#[derive(Debug, Deserialize, Validate)]
pub struct SetupOwnerRequest {
    #[validate(length(min = 1, max = 120))]
    pub display_name: Option<String>,
    #[validate(email)]
    pub email: Option<String>,
    #[validate(length(min = 8, max = 72))]
    pub password: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SetupRequest {
    #[validate(length(min = 1, max = 120))]
    pub restaurant_name: String,
    #[validate(length(min = 1, max = 120))]
    pub branch_name: String,
    #[validate(length(min = 1, max = 120))]
    pub owner_name: Option<String>,
    #[validate(length(min = 4, max = 8))]
    pub pin: Option<String>,
    pub owner: Option<SetupOwnerRequest>,
}

#[derive(Debug, Serialize)]
pub struct SetupResponse {
    pub restaurant_id: String,
    pub branch_id: String,
    pub user_id: String,
}

pub async fn setup_handler(
    pool: web::Data<DbPool>,
    body: web::Json<SetupRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;

    // Support both M1 shape and TS-compatible shape.
    let owner_name = body
        .owner
        .as_ref()
        .and_then(|o| o.display_name.clone())
        .or_else(|| body.owner_name.clone())
        .ok_or_else(|| ApiError::BadRequest("owner_name is required".to_owned()))?;
    let pin = body
        .pin
        .clone()
        .ok_or_else(|| ApiError::BadRequest("pin is required".to_owned()))?;
    if !pin.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ApiError::BadRequest("pin must contain only digits".to_owned()).into());
    }

    let pin_hash = Argon2::default()
        .hash_password(pin.as_bytes())
        .map_err(|error| ApiError::Internal(error.to_string()))?
        .to_string();
    let password_hash =
        if let Some(password) = body.owner.as_ref().and_then(|o| o.password.as_deref()) {
            Some(
                Argon2::default()
                    .hash_password(password.as_bytes())
                    .map_err(|error| ApiError::Internal(error.to_string()))?
                    .to_string(),
            )
        } else {
            None
        };
    let email = body.owner.as_ref().and_then(|o| o.email.clone());

    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let result = setup(
        &mut connection,
        SetupParams {
            restaurant_name: &body.restaurant_name,
            branch_name: &body.branch_name,
            owner_name: &owner_name,
            pin_hash: &pin_hash,
            email: email.as_deref(),
            password_hash: password_hash.as_deref(),
        },
    )
    .await
    .map_err(ApiError::from)?;

    Ok(web::Json(SetupResponse {
        restaurant_id: result.restaurant_id.to_string(),
        branch_id: result.branch_id.to_string(),
        user_id: result.user_id.to_string(),
    })
    .customize()
    .with_status(StatusCode::CREATED))
}
