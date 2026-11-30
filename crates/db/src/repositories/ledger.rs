//! Double-entry payment posting. Every payment writes two balanced rows.

use chrono::Utc;
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{ledger_entries, orders};

/// Close a ready order and post `debit cash / credit revenue` atomically.
pub async fn pay_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
) -> Result<String, DbError> {
    conn.transaction(async move |conn| {
        let total_cents: i64 = orders::table
            .filter(orders::id.eq(order_id))
            .filter(orders::tenant_id.eq(tenant_id))
            .filter(orders::branch_id.eq(branch_id))
            .filter(orders::status.eq("ready"))
            .select(orders::total_cents)
            .first(&mut *conn)
            .await
            .optional()?
            .ok_or_else(|| DbError::Conflict("order is not ready to pay".to_owned()))?;

        let updated = diesel::update(
            orders::table
                .filter(orders::id.eq(order_id))
                .filter(orders::status.eq("ready")),
        )
        .set((orders::status.eq("paid"), orders::paid_at.eq(Utc::now())))
        .execute(&mut *conn)
        .await?;
        if updated == 0 {
            return Err(DbError::Conflict("order is not ready to pay".to_owned()));
        }

        for (account, direction) in [("assets:cash", "debit"), ("revenue:sales", "credit")] {
            diesel::insert_into(ledger_entries::table)
                .values((
                    ledger_entries::tenant_id.eq(tenant_id),
                    ledger_entries::branch_id.eq(branch_id),
                    ledger_entries::order_id.eq(order_id),
                    ledger_entries::account.eq(account),
                    ledger_entries::direction.eq(direction),
                    ledger_entries::amount_cents.eq(total_cents),
                ))
                .execute(&mut *conn)
                .await?;
        }

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "payment.recorded",
            "order",
            &order_id.to_string(),
        )
        .await?;
        Ok("paid".to_owned())
    })
    .await
}
