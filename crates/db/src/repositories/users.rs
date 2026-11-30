//! User and role management.

use chrono::Utc;
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{role_permissions, user_roles, users};

pub struct UserRow {
    pub id: Uuid,
    pub display_name: String,
    pub email: Option<String>,
    pub is_active: bool,
    pub role_keys: Vec<String>,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

pub struct NewUser {
    pub display_name: String,
    pub email: Option<String>,
    pub pin_hash: Option<String>,
    pub password_hash: Option<String>,
    pub role_keys: Vec<String>,
}

/// Partial update for an existing user; `None` fields are left untouched.
pub struct UpdateUser {
    pub display_name: Option<String>,
    /// `Some(None)` clears the email; `Some(Some(x))` sets it.
    pub email: Option<Option<String>>,
    pub is_active: Option<bool>,
    pub role_keys: Option<Vec<String>>,
}

pub async fn list_users(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
) -> Result<Vec<UserRow>, DbError> {
    let rows = users::table
        .filter(users::restaurant_id.eq(tenant_id))
        .select((
            users::id,
            users::display_name,
            users::email,
            users::is_active,
            users::created_at,
            users::updated_at,
        ))
        .order(users::created_at.asc())
        .load::<(
            Uuid,
            String,
            Option<String>,
            bool,
            chrono::DateTime<Utc>,
            chrono::DateTime<Utc>,
        )>(conn)
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for (id, display_name, email, is_active, created_at, updated_at) in rows {
        let role_keys = user_roles::table
            .filter(user_roles::user_id.eq(id))
            .select(user_roles::role_key)
            .order(user_roles::role_key.asc())
            .load::<String>(conn)
            .await?;
        out.push(UserRow {
            id,
            display_name,
            email,
            is_active,
            role_keys,
            created_at,
            updated_at,
        });
    }
    Ok(out)
}

pub async fn create_user(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    input: NewUser,
) -> Result<UserRow, DbError> {
    let id = Uuid::new_v4();
    let primary_role = input
        .role_keys
        .first()
        .cloned()
        .unwrap_or_else(|| "cashier".to_owned());
    let pin_hash = input.pin_hash.unwrap_or_else(|| "!disabled".to_owned());
    let role_keys = input.role_keys.clone();
    let role_keys_for_tx = role_keys.clone();
    let display_name = input.display_name.clone();
    let display_name_for_tx = display_name.clone();
    let email = input.email.clone();
    let email_for_tx = email.clone();
    let password_hash = input.password_hash.clone();
    conn.transaction::<_, DbError, _>(async move |conn| {
        diesel::insert_into(users::table)
            .values((
                users::id.eq(id),
                users::restaurant_id.eq(tenant_id),
                users::branch_id.eq(branch_id),
                users::display_name.eq(&display_name_for_tx),
                users::pin_hash.eq(&pin_hash),
                users::role.eq(&primary_role),
                users::email.eq(&email_for_tx),
                users::password_hash.eq(&password_hash),
                users::is_active.eq(true),
            ))
            .execute(&mut *conn)
            .await?;
        for role_key in &role_keys_for_tx {
            diesel::insert_into(user_roles::table)
                .values((
                    user_roles::user_id.eq(id),
                    user_roles::role_key.eq(role_key),
                ))
                .execute(&mut *conn)
                .await?;
        }
        crate::repositories::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "users.created",
            "user",
            &id.to_string(),
        )
        .await?;
        Ok(())
    })
    .await?;

    Ok(UserRow {
        id,
        display_name,
        email,
        is_active: true,
        role_keys,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    })
}

pub async fn list_roles(
    conn: &mut AsyncPgConnection,
) -> Result<Vec<(String, Vec<String>)>, DbError> {
    let rows = role_permissions::table
        .select((role_permissions::role, role_permissions::permission))
        .order((
            role_permissions::role.asc(),
            role_permissions::permission.asc(),
        ))
        .load::<(String, String)>(conn)
        .await?;
    let mut map: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for (role, permission) in rows {
        map.entry(role).or_default().push(permission);
    }
    Ok(map.into_iter().collect())
}

pub async fn reset_pin(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    user_id: Uuid,
    pin_hash: &str,
) -> Result<(), DbError> {
    conn.transaction::<_, DbError, _>(async move |conn| {
        let updated = diesel::update(
            users::table
                .filter(users::id.eq(user_id))
                .filter(users::restaurant_id.eq(tenant_id)),
        )
        .set((
            users::pin_hash.eq(pin_hash),
            users::failed_attempts.eq(0),
            users::locked_until.eq(None::<chrono::DateTime<Utc>>),
            users::updated_at.eq(Utc::now()),
        ))
        .execute(&mut *conn)
        .await?;
        if updated == 0 {
            return Err(DbError::NotFound("user not found".to_owned()));
        }
        crate::repositories::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "users.pin_reset",
            "user",
            &user_id.to_string(),
        )
        .await?;
        Ok(())
    })
    .await
}

pub async fn update_user(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    user_id: Uuid,
    changes: UpdateUser,
) -> Result<UserRow, DbError> {
    let UpdateUser {
        display_name,
        email,
        is_active,
        role_keys,
    } = changes;
    conn.transaction::<_, DbError, _>(async move |conn| {
        let exists = users::table
            .filter(users::id.eq(user_id))
            .filter(users::restaurant_id.eq(tenant_id))
            .select(users::id)
            .first::<Uuid>(&mut *conn)
            .await
            .optional()?;
        if exists.is_none() {
            return Err(DbError::NotFound("user not found".to_owned()));
        }
        if let Some(name) = display_name.as_ref() {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set((
                    users::display_name.eq(name),
                    users::updated_at.eq(Utc::now()),
                ))
                .execute(&mut *conn)
                .await?;
        }
        if let Some(email) = email.as_ref() {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set((
                    users::email.eq(email.clone()),
                    users::updated_at.eq(Utc::now()),
                ))
                .execute(&mut *conn)
                .await?;
        }
        if let Some(active) = is_active {
            diesel::update(users::table.filter(users::id.eq(user_id)))
                .set((
                    users::is_active.eq(active),
                    users::updated_at.eq(Utc::now()),
                ))
                .execute(&mut *conn)
                .await?;
        }
        if let Some(role_keys) = role_keys.as_ref() {
            diesel::delete(user_roles::table.filter(user_roles::user_id.eq(user_id)))
                .execute(&mut *conn)
                .await?;
            for role_key in role_keys {
                diesel::insert_into(user_roles::table)
                    .values((
                        user_roles::user_id.eq(user_id),
                        user_roles::role_key.eq(role_key),
                    ))
                    .execute(&mut *conn)
                    .await?;
            }
            if let Some(primary) = role_keys.first() {
                diesel::update(users::table.filter(users::id.eq(user_id)))
                    .set((users::role.eq(primary), users::updated_at.eq(Utc::now())))
                    .execute(&mut *conn)
                    .await?;
            }
        }
        crate::repositories::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "users.updated",
            "user",
            &user_id.to_string(),
        )
        .await?;
        Ok(())
    })
    .await?;

    let mut conn2 = conn;
    let row = users::table
        .filter(users::id.eq(user_id))
        .select((
            users::id,
            users::display_name,
            users::email,
            users::is_active,
            users::created_at,
            users::updated_at,
        ))
        .first::<(
            Uuid,
            String,
            Option<String>,
            bool,
            chrono::DateTime<Utc>,
            chrono::DateTime<Utc>,
        )>(&mut conn2)
        .await?;
    let role_keys = user_roles::table
        .filter(user_roles::user_id.eq(user_id))
        .select(user_roles::role_key)
        .order(user_roles::role_key.asc())
        .load::<String>(&mut conn2)
        .await?;
    Ok(UserRow {
        id: row.0,
        display_name: row.1,
        email: row.2,
        is_active: row.3,
        role_keys,
        created_at: row.4,
        updated_at: row.5,
    })
}
