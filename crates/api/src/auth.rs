//! PIN login with a database-backed session token in an HttpOnly cookie.

use actix_session::Session;
use actix_web::{Responder, Result, web};
use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use chrono::{Duration, Utc};
use diesel::ExpressionMethods;
use diesel::QueryDsl;
use diesel_async::RunQueryDsl;
use ros_db::DbPool;
use ros_db::repositories::identity::{
    LoginUser, find_active_login_users, record_failed_attempt, record_success,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::auth_guard::{Authenticated, CatalogRead};
use crate::error::ApiError;

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(length(min = 4, max = 8))]
    pub pin: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PasswordLoginRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8, max = 72))]
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub email: Option<String>,
    #[serde(rename = "branchId")]
    pub branch_id: String,
    #[serde(rename = "deviceId")]
    pub device_id: Option<String>,
    pub roles: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthEnvelope {
    pub user: UserResponse,
    // M1 backward compat
    pub user_id: String,
    pub role: String,
    pub restaurant_id: String,
    pub branch_id: String,
}

fn verify_secret(hash: &str, secret: &str) -> Result<bool, ApiError> {
    let parsed_hash =
        PasswordHash::new(hash).map_err(|error| ApiError::Internal(error.to_string()))?;
    Ok(Argon2::default()
        .verify_password(secret.as_bytes(), &parsed_hash)
        .is_ok())
}

async fn issue_session(
    connection: &mut diesel_async::AsyncPgConnection,
    session: &Session,
    user: &ros_db::repositories::identity::LoginUser,
) -> Result<(), ApiError> {
    let token = Uuid::new_v4().to_string();
    record_success(
        connection,
        user.id,
        user.restaurant_id,
        user.branch_id,
        &token,
        Utc::now() + Duration::hours(12),
    )
    .await
    .map_err(ApiError::from)?;
    session
        .insert("sid", &token)
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    Ok(())
}

fn user_response(user: ros_db::repositories::identity::LoginUser) -> AuthEnvelope {
    AuthEnvelope {
        user_id: user.id.to_string(),
        role: user.role.clone(),
        restaurant_id: user.restaurant_id.to_string(),
        branch_id: user.branch_id.to_string(),
        user: UserResponse {
            id: user.id.to_string(),
            display_name: user.display_name,
            email: user.email,
            branch_id: user.branch_id.to_string(),
            device_id: None,
            roles: vec![user.role],
        },
    }
}

pub async fn login_handler(
    pool: web::Data<DbPool>,
    session: Session,
    body: web::Json<LoginRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    if !body.pin.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ApiError::BadRequest("pin must contain only digits".to_owned()).into());
    }
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let candidates = find_active_login_users(&mut connection)
        .await
        .map_err(ApiError::from)?;
    if candidates.is_empty() {
        return Err(ApiError::Unauthorized.into());
    }

    // Match the PIN against every active user; locked users are skipped but
    // remembered so the M1 lockout message (401) still applies when relevant.
    let mut matched: Option<LoginUser> = None;
    let mut locked_seen: Option<LoginUser> = None;
    for user in candidates {
        if user
            .locked_until
            .is_some_and(|locked_until| locked_until > Utc::now())
        {
            if locked_seen.is_none() {
                locked_seen = Some(user);
            }
            continue;
        }
        if verify_secret(&user.pin_hash, &body.pin)? {
            matched = Some(user);
            break;
        }
    }

    let Some(user) = matched else {
        // Failed PIN: charge the attempt to the first unlocked user (M1
        // lockout semantics); when everyone is locked just report 401.
        if locked_seen.is_some() {
            return Err(ApiError::Unauthorized.into());
        }
        let attribution = find_active_login_users(&mut connection)
            .await
            .map_err(ApiError::from)?
            .into_iter()
            .next();
        if let Some(user) = attribution {
            let attempts_after = user.failed_attempts + 1;
            record_failed_attempt(
                &mut connection,
                user.id,
                user.restaurant_id,
                user.branch_id,
                attempts_after,
            )
            .await
            .map_err(ApiError::from)?;
        }
        return Err(ApiError::Unauthorized.into());
    };

    issue_session(&mut connection, &session, &user).await?;
    Ok(web::Json(user_response(user)))
}

pub async fn password_login_handler(
    pool: web::Data<DbPool>,
    session: Session,
    body: web::Json<PasswordLoginRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let email = body.email.trim().to_lowercase();
    let user = ros_db::repositories::identity::find_user_by_email(&mut connection, &email)
        .await
        .map_err(ApiError::from)?
        .ok_or(ApiError::Unauthorized)?;
    if user
        .locked_until
        .is_some_and(|locked_until| locked_until > Utc::now())
    {
        return Err(ApiError::Unauthorized.into());
    }
    let Some(hash) = user.password_hash.as_deref() else {
        return Err(ApiError::Unauthorized.into());
    };
    if !verify_secret(hash, &body.password)? {
        let attempts_after = user.failed_attempts + 1;
        record_failed_attempt(
            &mut connection,
            user.id,
            user.restaurant_id,
            user.branch_id,
            attempts_after,
        )
        .await
        .map_err(ApiError::from)?;
        return Err(ApiError::Unauthorized.into());
    }
    issue_session(&mut connection, &session, &user).await?;
    Ok(web::Json(user_response(user)))
}

pub async fn logout_handler(session: Session) -> impl Responder {
    session.clear();
    web::Json(serde_json::json!({ "status": "ok" }))
}

pub async fn me_handler(pool: web::Data<DbPool>, guard: Authenticated) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let user = ros_db::schema::users::table
        .filter(ros_db::schema::users::id.eq(guard.0.user_id))
        .select((
            ros_db::schema::users::id,
            ros_db::schema::users::display_name,
            ros_db::schema::users::email,
            ros_db::schema::users::branch_id,
            ros_db::schema::users::role,
        ))
        .first::<(Uuid, String, Option<String>, Uuid, String)>(&mut connection)
        .await
        .map_err(ApiError::from)?;
    Ok(web::Json(AuthEnvelope {
        user_id: user.0.to_string(),
        role: user.4.clone(),
        restaurant_id: guard.0.restaurant_id.to_string(),
        branch_id: user.3.to_string(),
        user: UserResponse {
            id: user.0.to_string(),
            display_name: user.1,
            email: user.2,
            branch_id: user.3.to_string(),
            device_id: None,
            roles: vec![user.4],
        },
    }))
}

pub async fn whoami_handler(pool: web::Data<DbPool>, guard: CatalogRead) -> Result<impl Responder> {
    me_handler(pool, Authenticated(guard.0)).await
}
