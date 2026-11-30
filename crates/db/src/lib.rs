//! Database layer for the Rust rewrite. Only this crate owns SQL and Diesel types.

use diesel::QueryDsl;
use diesel::result::ConnectionError;
use diesel::sql_query;
use diesel_async::pooled_connection::deadpool::Pool;
use diesel_async::pooled_connection::{AsyncDieselConnectionManager, ManagerConfig};
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl, SimpleAsyncConnection};
use thiserror::Error;

pub mod repositories;
pub mod schema;

diesel::table! {
    __ros_migrations (version) {
        version -> Text,
        applied_at -> Timestamptz,
    }
}

/// (version, up SQL) pairs. Each SQL file is embedded at compile time.
const MIGRATIONS: &[(&str, &str)] = &[
    ("0001_init", include_str!("../migrations/0001_init/up.sql")),
    (
        "0002_identity",
        include_str!("../migrations/0002_identity/up.sql"),
    ),
    (
        "0003_catalog",
        include_str!("../migrations/0003_catalog/up.sql"),
    ),
    (
        "0004_orders",
        include_str!("../migrations/0004_orders/up.sql"),
    ),
    (
        "0005_kitchen",
        include_str!("../migrations/0005_kitchen/up.sql"),
    ),
    (
        "0006_payment",
        include_str!("../migrations/0006_payment/up.sql"),
    ),
    ("0007_rbac", include_str!("../migrations/0007_rbac/up.sql")),
    (
        "0008_identity_full",
        include_str!("../migrations/0008_identity_full/up.sql"),
    ),
    (
        "0009_users",
        include_str!("../migrations/0009_users/up.sql"),
    ),
    (
        "0010_catalog_full",
        include_str!("../migrations/0010_catalog_full/up.sql"),
    ),
    (
        "0011_modifier_combos",
        include_str!("../migrations/0011_modifier_combos/up.sql"),
    ),
    (
        "0012_orders_full",
        include_str!("../migrations/0012_orders_full/up.sql"),
    ),
    (
        "0013_orders_ops",
        include_str!("../migrations/0013_orders_ops/up.sql"),
    ),
    (
        "0014_kitchen_full",
        include_str!("../migrations/0014_kitchen_full/up.sql"),
    ),
];

/// Shared PostgreSQL connection pool.
pub type DbPool = Pool<AsyncPgConnection>;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("database connection failed: {0}")]
    Connection(#[from] ConnectionError),
    #[error("connection pool failed: {0}")]
    Pool(String),
    #[error("migration failed: {0}")]
    Migration(String),
    #[error("query failed: {0}")]
    Query(diesel::result::Error),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("not found: {0}")]
    NotFound(String),
}

/// Map a raw Diesel error into `DbError`, translating unique-key violations
/// into [`DbError::Conflict`] so duplicate names surface as HTTP 409 instead
/// of a 500. Every other query error keeps the plain `Query` wrapper.
impl From<diesel::result::Error> for DbError {
    fn from(error: diesel::result::Error) -> Self {
        if let diesel::result::Error::DatabaseError(kind, info) = &error
            && *kind == diesel::result::DatabaseErrorKind::UniqueViolation
        {
            let constraint = info
                .constraint_name()
                .map(|name| name.to_owned())
                .unwrap_or_else(|| "unique constraint".to_owned());
            return Self::Conflict(format!("duplicate ({constraint})"));
        }
        Self::Query(error)
    }
}

/// Build a pool. Callers that need an isolated schema pass a URL with
/// `options=-c search_path=<schema>`; every pooled connection then uses it.
pub async fn build_pool(database_url: &str) -> Result<DbPool, DbError> {
    let manager = AsyncDieselConnectionManager::<AsyncPgConnection>::new_with_config(
        database_url.to_owned(),
        ManagerConfig::default(),
    );
    Pool::builder(manager)
        .max_size(10)
        .build()
        .map_err(|error| DbError::Pool(error.to_string()))
}

/// Apply pending SQL migrations in order, recording each version in the same
/// database. Pure async path: no libpq and no blocking runtime required.
pub async fn run_migrations(database_url: &str) -> Result<(), DbError> {
    let mut connection = AsyncPgConnection::establish(database_url).await?;
    connection
        .batch_execute(
            "CREATE TABLE IF NOT EXISTS __ros_migrations (\
                version TEXT PRIMARY KEY, \
                applied_at TIMESTAMPTZ NOT NULL DEFAULT now()\
             )",
        )
        .await
        .map_err(|error| DbError::Migration(error.to_string()))?;

    let applied = __ros_migrations::table
        .select(__ros_migrations::version)
        .load::<String>(&mut connection)
        .await?;

    for (version, sql) in MIGRATIONS {
        if applied.contains(&version.to_string()) {
            continue;
        }
        connection
            .batch_execute(sql)
            .await
            .map_err(|error| DbError::Migration(format!("{version}: {error}")))?;
        sql_query(format!(
            "INSERT INTO __ros_migrations (version) VALUES ('{version}')"
        ))
        .execute(&mut connection)
        .await?;
    }

    Ok(())
}
