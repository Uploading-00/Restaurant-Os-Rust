//! Default-deny permission guards. Identity and permissions are read from the
//! database on every request; the cookie only carries an opaque session token.

use std::future::Future;
use std::pin::Pin;

use actix_session::Session;
use actix_web::dev::Payload;
use actix_web::{FromRequest, HttpRequest, web};
use chrono::{DateTime, Utc};
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

use crate::error::ApiError;
use ros_db::DbPool;
use ros_db::schema::{role_permissions, sessions, users};

#[derive(Clone, Debug)]
pub struct AuthContext {
    pub user_id: Uuid,
    pub restaurant_id: Uuid,
    pub branch_id: Uuid,
    pub role: String,
}

#[derive(Clone, Debug)]
pub struct Authenticated(pub AuthContext);

impl FromRequest for Authenticated {
    type Error = ApiError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            let (_pool, context) = authenticate(&req).await?;
            Ok(Self(context))
        })
    }
}

async fn authenticate(req: &HttpRequest) -> Result<(DbPool, AuthContext), ApiError> {
    let data = web::Data::<DbPool>::extract(req)
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let pool = data.get_ref().clone();
    let session = Session::extract(req)
        .await
        .expect("session middleware is always installed");
    let token: String = session
        .get("sid")
        .map_err(|error| ApiError::Internal(error.to_string()))?
        .ok_or(ApiError::Unauthorized)?;

    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;

    let (user_id, restaurant_id, branch_id) = sessions::table
        .filter(sessions::token.eq(token))
        .filter(sessions::expires_at.gt(Utc::now()))
        .select((
            sessions::user_id,
            sessions::restaurant_id,
            sessions::branch_id,
        ))
        .first::<(Uuid, Uuid, Uuid)>(&mut connection)
        .await
        .optional()?
        .ok_or(ApiError::Unauthorized)?;

    let (role, locked_until): (String, Option<DateTime<Utc>>) = users::table
        .filter(users::id.eq(user_id))
        .select((users::role, users::locked_until))
        .first(&mut connection)
        .await
        .optional()?
        .ok_or(ApiError::Unauthorized)?;

    if locked_until.is_some_and(|until| until > Utc::now()) {
        return Err(ApiError::Unauthorized);
    }

    Ok((
        pool,
        AuthContext {
            user_id,
            restaurant_id,
            branch_id,
            role,
        },
    ))
}

macro_rules! permission_guard {
    ($name:ident, $permission:literal) => {
        #[derive(Clone, Debug)]
        pub struct $name(pub AuthContext);

        impl FromRequest for $name {
            type Error = ApiError;
            type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

            fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
                let req = req.clone();
                Box::pin(async move {
                    let (pool, context) = authenticate(&req).await?;
                    let mut connection = pool
                        .get()
                        .await
                        .map_err(|error| ApiError::Internal(error.to_string()))?;
                    let granted: i64 = role_permissions::table
                        .filter(role_permissions::role.eq(&context.role))
                        .filter(role_permissions::permission.eq($permission))
                        .count()
                        .get_result(&mut connection)
                        .await?;
                    if granted == 0 {
                        return Err(ApiError::Forbidden);
                    }
                    Ok(Self(context))
                })
            }
        }
    };
}

// Dot-key permissions aligned with @ros/shared/permissions.
permission_guard!(CatalogRead, "catalog.read");
permission_guard!(CatalogWrite, "catalog.write");
permission_guard!(OrdersCreate, "orders.create");
permission_guard!(OrdersRead, "orders.read");
permission_guard!(OrdersVoid, "orders.void");
permission_guard!(OrdersRefund, "orders.refund");
permission_guard!(OrdersReprint, "orders.reprint");
permission_guard!(KdsRead, "kds.read");
permission_guard!(KdsWrite, "kds.write");
permission_guard!(UsersRead, "users.read");
permission_guard!(UsersWrite, "users.write");
permission_guard!(RolesWrite, "roles.write");
permission_guard!(BranchRead, "branch.read");
permission_guard!(BranchWrite, "branch.write");
permission_guard!(ShiftsOpen, "shifts.open");
permission_guard!(ShiftsClose, "shifts.close");
permission_guard!(ShiftsForceClose, "shifts.force_close");
permission_guard!(CashMove, "cash.move");
permission_guard!(DrawerOpen, "drawer.open");
permission_guard!(ReportsRead, "reports.read");
permission_guard!(AuditRead, "audit.read");
permission_guard!(FloorRead, "floor.read");
permission_guard!(FloorWrite, "floor.write");
permission_guard!(AvailabilityWrite, "availability.write");

// Legacy aliases kept while M1 routes still exist.
pub use KdsWrite as KitchenManage;
pub use OrdersCreate as PaymentsCreate;

/// Extractor for `PATCH /catalog/items/{id}`: grants full access with
/// `catalog.write`, or limited access (availability toggle only) with
/// `availability.write`. The second tuple field reports which one matched.
pub struct CatalogItemPatch(pub AuthContext, pub bool);

impl FromRequest for CatalogItemPatch {
    type Error = ApiError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            let (pool, context) = authenticate(&req).await?;
            let mut connection = pool
                .get()
                .await
                .map_err(|error| ApiError::Internal(error.to_string()))?;
            for (permission, full) in [("catalog.write", true), ("availability.write", false)] {
                let granted: i64 = role_permissions::table
                    .filter(role_permissions::role.eq(&context.role))
                    .filter(role_permissions::permission.eq(permission))
                    .count()
                    .get_result(&mut connection)
                    .await
                    .map_err(ApiError::from)?;
                if granted > 0 {
                    return Ok(Self(context, full));
                }
            }
            Err(ApiError::Forbidden)
        })
    }
}
