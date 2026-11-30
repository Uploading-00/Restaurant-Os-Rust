//! Tenant, user and session persistence.

use chrono::{DateTime, Duration, Utc};
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{branches, restaurants, sessions, users};

pub const MAX_LOGIN_ATTEMPTS: i32 = 5;
pub const LOCK_DURATION: Duration = Duration::minutes(15);

pub struct SetupParams<'a> {
    pub restaurant_name: &'a str,
    pub branch_name: &'a str,
    pub owner_name: &'a str,
    pub pin_hash: &'a str,
    pub email: Option<&'a str>,
    pub password_hash: Option<&'a str>,
}

pub struct SetupResult {
    pub restaurant_id: Uuid,
    pub branch_id: Uuid,
    pub user_id: Uuid,
}

pub struct LoginUser {
    pub id: Uuid,
    pub restaurant_id: Uuid,
    pub branch_id: Uuid,
    pub display_name: String,
    pub email: Option<String>,
    pub pin_hash: String,
    pub password_hash: Option<String>,
    pub role: String,
    pub failed_attempts: i32,
    pub locked_until: Option<DateTime<Utc>>,
}

/// Create the restaurant, its first branch and the owner account exactly once.
pub async fn setup(
    conn: &mut AsyncPgConnection,
    params: SetupParams<'_>,
) -> Result<SetupResult, DbError> {
    let existing: i64 = restaurants::table.count().get_result(conn).await?;
    if existing > 0 {
        return Err(DbError::Conflict("setup already completed".to_owned()));
    }

    let restaurant_name = params.restaurant_name.to_owned();
    let branch_name = params.branch_name.to_owned();
    let owner_name = params.owner_name.to_owned();
    let pin_hash = params.pin_hash.to_owned();
    let email = params.email.map(ToOwned::to_owned);
    let password_hash = params.password_hash.map(ToOwned::to_owned);

    conn.transaction(async move |conn| {
        let restaurant_id = Uuid::new_v4();
        let branch_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        diesel::insert_into(restaurants::table)
            .values((
                restaurants::id.eq(restaurant_id),
                restaurants::name.eq(restaurant_name),
                restaurants::currency.eq("MAD"),
                restaurants::tax_rate_bps.eq(0i32),
            ))
            .execute(&mut *conn)
            .await?;

        diesel::insert_into(branches::table)
            .values((
                branches::id.eq(branch_id),
                branches::restaurant_id.eq(restaurant_id),
                branches::name.eq(branch_name),
            ))
            .execute(&mut *conn)
            .await?;

        diesel::insert_into(users::table)
            .values((
                users::id.eq(user_id),
                users::restaurant_id.eq(restaurant_id),
                users::branch_id.eq(branch_id),
                users::display_name.eq(owner_name),
                users::pin_hash.eq(pin_hash),
                users::role.eq("owner"),
                users::email.eq(email),
                users::password_hash.eq(password_hash),
            ))
            .execute(&mut *conn)
            .await?;

        super::insert_audit(
            &mut *conn,
            restaurant_id,
            branch_id,
            Some(user_id),
            "setup.completed",
            "restaurant",
            &restaurant_id.to_string(),
        )
        .await?;

        Ok(SetupResult {
            restaurant_id,
            branch_id,
            user_id,
        })
    })
    .await
}

/// All active login candidates, oldest first. PIN matching happens in the API
/// layer (argon2 verification), so every user of the deployment is returned.
pub async fn find_active_login_users(
    conn: &mut AsyncPgConnection,
) -> Result<Vec<LoginUser>, DbError> {
    let rows = users::table
        .filter(users::is_active.eq(true))
        .order(users::created_at.asc())
        .select((
            users::id,
            users::restaurant_id,
            users::branch_id,
            users::display_name,
            users::email,
            users::pin_hash,
            users::password_hash,
            users::role,
            users::failed_attempts,
            users::locked_until,
        ))
        .load::<(
            Uuid,
            Uuid,
            Uuid,
            String,
            Option<String>,
            String,
            Option<String>,
            String,
            i32,
            Option<DateTime<Utc>>,
        )>(conn)
        .await?;

    Ok(rows
        .into_iter()
        .map(
            |(
                id,
                restaurant_id,
                branch_id,
                display_name,
                email,
                pin_hash,
                password_hash,
                role,
                failed_attempts,
                locked_until,
            )| LoginUser {
                id,
                restaurant_id,
                branch_id,
                display_name,
                email,
                pin_hash,
                password_hash,
                role,
                failed_attempts,
                locked_until,
            },
        )
        .collect())
}

/// Atomically create a session and reset the failure counter.
pub async fn record_success(
    conn: &mut AsyncPgConnection,
    user_id: Uuid,
    restaurant_id: Uuid,
    branch_id: Uuid,
    token: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), DbError> {
    let token = token.to_owned();
    conn.transaction(async move |conn| {
        diesel::insert_into(sessions::table)
            .values((
                sessions::token.eq(&token),
                sessions::user_id.eq(user_id),
                sessions::restaurant_id.eq(restaurant_id),
                sessions::branch_id.eq(branch_id),
                sessions::expires_at.eq(expires_at),
            ))
            .execute(&mut *conn)
            .await?;

        diesel::update(users::table.filter(users::id.eq(user_id)))
            .set((
                users::failed_attempts.eq(0),
                users::locked_until.eq(None::<DateTime<Utc>>),
            ))
            .execute(&mut *conn)
            .await?;

        super::insert_audit(
            &mut *conn,
            restaurant_id,
            branch_id,
            Some(user_id),
            "auth.login_succeeded",
            "user",
            &user_id.to_string(),
        )
        .await?;
        Ok(())
    })
    .await
}

pub async fn find_user_by_email(
    conn: &mut AsyncPgConnection,
    email: &str,
) -> Result<Option<LoginUser>, DbError> {
    let row = users::table
        .filter(users::email.eq(email))
        .select((
            users::id,
            users::restaurant_id,
            users::branch_id,
            users::display_name,
            users::email,
            users::pin_hash,
            users::password_hash,
            users::role,
            users::failed_attempts,
            users::locked_until,
        ))
        .first::<(
            Uuid,
            Uuid,
            Uuid,
            String,
            Option<String>,
            String,
            Option<String>,
            String,
            i32,
            Option<DateTime<Utc>>,
        )>(conn)
        .await
        .optional()?;
    Ok(row.map(
        |(
            id,
            restaurant_id,
            branch_id,
            display_name,
            email,
            pin_hash,
            password_hash,
            role,
            failed_attempts,
            locked_until,
        )| LoginUser {
            id,
            restaurant_id,
            branch_id,
            display_name,
            email,
            pin_hash,
            password_hash,
            role,
            failed_attempts,
            locked_until,
        },
    ))
}

/// Atomically increment the counter and lock after the configured threshold.
pub async fn record_failed_attempt(
    conn: &mut AsyncPgConnection,
    user_id: Uuid,
    restaurant_id: Uuid,
    branch_id: Uuid,
    attempts_after: i32,
) -> Result<(), DbError> {
    conn.transaction(async move |conn| {
        diesel::update(users::table.filter(users::id.eq(user_id)))
            .set(users::failed_attempts.eq(users::failed_attempts + 1))
            .execute(&mut *conn)
            .await?;

        if attempts_after >= MAX_LOGIN_ATTEMPTS {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set(users::locked_until.eq(Utc::now() + LOCK_DURATION))
                .execute(&mut *conn)
                .await?;
        }

        super::insert_audit(
            &mut *conn,
            restaurant_id,
            branch_id,
            Some(user_id),
            "auth.login_failed",
            "user",
            &user_id.to_string(),
        )
        .await?;
        Ok(())
    })
    .await
}
