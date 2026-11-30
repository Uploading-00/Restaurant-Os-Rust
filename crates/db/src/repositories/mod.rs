//! Persistence operations. All multi-step writes happen inside a single transaction.

pub mod catalog;
pub mod identity;
pub mod kitchen;
pub mod ledger;
pub mod modifiers;
pub mod orders;
pub mod orders_ops;
pub mod users;

use diesel::ExpressionMethods;
use diesel_async::{AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::audit_log;

/// Append-only audit row. Always call this inside the same transaction as the
/// business change it describes.
pub async fn insert_audit(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Option<Uuid>,
    action: &str,
    entity_type: &str,
    entity_id: &str,
) -> Result<(), DbError> {
    diesel::insert_into(audit_log::table)
        .values((
            audit_log::tenant_id.eq(tenant_id),
            audit_log::branch_id.eq(branch_id),
            audit_log::actor_id.eq(actor_id),
            audit_log::action.eq(action),
            audit_log::entity_type.eq(entity_type),
            audit_log::entity_id.eq(entity_id),
        ))
        .execute(conn)
        .await?;
    Ok(())
}
