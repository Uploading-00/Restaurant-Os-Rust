//! Atomic operations for split, void, refund, reprint and complete.

use chrono::Utc;
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{ledger_entries, order_items, orders};

#[derive(Debug)]
pub struct SplitLine {
    pub line_id: Option<Uuid>,
    pub item_id: Option<Uuid>,
    pub quantity: i32,
}

pub struct SplitResult {
    pub original_id: Uuid,
    pub split_order_id: Uuid,
    pub original_status: String,
}

fn tax_parts(subtotal_cents: i64, tax_rate_bps: i32) -> i64 {
    let tax = ((subtotal_cents as i128 * tax_rate_bps as i128) + 5000) / 10000i128;
    i64::try_from(tax).unwrap_or(i64::MAX)
}

fn cents_checked(value: i64) -> Result<i64, DbError> {
    if value < 0 {
        Err(DbError::Conflict(
            "order totals cannot be negative".to_owned(),
        ))
    } else {
        Ok(value)
    }
}

pub async fn split_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
    splits: Vec<SplitLine>,
) -> Result<SplitResult, DbError> {
    conn.transaction(async move |conn| {
        let (status, tax_rate_bps): (String, i32) = orders::table
            .filter(orders::id.eq(order_id))
            .filter(orders::tenant_id.eq(tenant_id))
            .filter(orders::branch_id.eq(branch_id))
            .select((orders::status, orders::tax_rate_bps))
            .first(&mut *conn)
            .await
            .optional()?
            .ok_or_else(|| DbError::NotFound("order not found".to_owned()))?;
        if status != "draft" {
            return Err(DbError::Conflict(
                "only draft orders can be split".to_owned(),
            ));
        }
        if splits.is_empty() {
            return Err(DbError::Conflict(
                "split requires at least one line".to_owned(),
            ));
        }

        let mut split_lines: Vec<(Uuid, String, i64, i32, i64)> = Vec::new();
        for split in splits {
            if split.quantity < 1 {
                return Err(DbError::Conflict(
                    "split quantity must be positive".to_owned(),
                ));
            }
            let line = if let Some(line_id) = split.line_id {
                order_items::table
                    .filter(order_items::id.eq(line_id))
                    .filter(order_items::order_id.eq(order_id))
                    .select((
                        order_items::id,
                        order_items::name_snapshot,
                        order_items::unit_price_cents,
                        order_items::quantity,
                        order_items::line_total_cents,
                    ))
                    .first::<(Uuid, String, i64, i32, i64)>(&mut *conn)
                    .await
                    .optional()?
            } else if let Some(item_id) = split.item_id {
                order_items::table
                    .filter(order_items::order_id.eq(order_id))
                    .filter(order_items::item_id.eq(item_id))
                    .select((
                        order_items::id,
                        order_items::name_snapshot,
                        order_items::unit_price_cents,
                        order_items::quantity,
                        order_items::line_total_cents,
                    ))
                    .first::<(Uuid, String, i64, i32, i64)>(&mut *conn)
                    .await
                    .optional()?
            } else {
                None
            }
            .ok_or_else(|| DbError::NotFound("order line not found".to_owned()))?;
            if split.quantity > line.3 {
                return Err(DbError::Conflict(
                    "split quantity exceeds line quantity".to_owned(),
                ));
            }
            split_lines.push((
                line.0,
                line.1,
                line.2,
                split.quantity,
                split.quantity as i64 * line.2,
            ));
        }

        let child_id = Uuid::new_v4();
        let child_subtotal: i64 = split_lines.iter().try_fold(0_i64, |sum, line| {
            sum.checked_add(line.4)
                .ok_or_else(|| DbError::Conflict("split subtotal overflow".to_owned()))
        })?;
        let child_tax = tax_parts(child_subtotal, tax_rate_bps);
        let child_total = cents_checked(
            child_subtotal
                .checked_add(child_tax)
                .ok_or_else(|| DbError::Conflict("split total overflow".to_owned()))?,
        )?;

        diesel::insert_into(orders::table)
            .values((
                orders::id.eq(child_id),
                orders::tenant_id.eq(tenant_id),
                orders::branch_id.eq(branch_id),
                orders::status.eq("draft"),
                orders::subtotal_cents.eq(child_subtotal),
                orders::tax_cents.eq(child_tax),
                orders::total_cents.eq(child_total),
                orders::tax_rate_bps.eq(tax_rate_bps),
                orders::created_by.eq(actor_id),
            ))
            .execute(&mut *conn)
            .await?;

        for (line_id, name, unit_price, quantity, line_total) in &split_lines {
            let (item_id, remaining) = order_items::table
                .filter(order_items::id.eq(*line_id))
                .select((order_items::item_id, order_items::quantity))
                .first::<(Uuid, i32)>(&mut *conn)
                .await?;
            let remaining = remaining
                .checked_sub(*quantity)
                .ok_or_else(|| DbError::Conflict("invalid split quantity".to_owned()))?;
            if remaining == 0 {
                diesel::delete(order_items::table.filter(order_items::id.eq(*line_id)))
                    .execute(&mut *conn)
                    .await?;
            } else {
                diesel::update(order_items::table.filter(order_items::id.eq(*line_id)))
                    .set((
                        order_items::quantity.eq(remaining),
                        order_items::line_total_cents.eq(*unit_price * remaining as i64),
                    ))
                    .execute(&mut *conn)
                    .await?;
            }
            diesel::insert_into(order_items::table)
                .values((
                    order_items::id.eq(Uuid::new_v4()),
                    order_items::order_id.eq(child_id),
                    order_items::item_id.eq(item_id),
                    order_items::name_snapshot.eq(name),
                    order_items::unit_price_cents.eq(*unit_price),
                    order_items::quantity.eq(*quantity),
                    order_items::line_total_cents.eq(*line_total),
                ))
                .execute(&mut *conn)
                .await?;
        }

        let original_subtotal: i64 = order_items::table
            .filter(order_items::order_id.eq(order_id))
            .select(order_items::line_total_cents)
            .load::<i64>(&mut *conn)
            .await?
            .into_iter()
            .try_fold(0_i64, |sum, value| sum.checked_add(value))
            .ok_or_else(|| DbError::Conflict("original subtotal overflow".to_owned()))?;
        let original_tax = tax_parts(original_subtotal, tax_rate_bps);
        let original_total = cents_checked(
            original_subtotal
                .checked_add(original_tax)
                .ok_or_else(|| DbError::Conflict("original total overflow".to_owned()))?,
        )?;
        diesel::update(orders::table.filter(orders::id.eq(order_id)))
            .set((
                orders::subtotal_cents.eq(original_subtotal),
                orders::tax_cents.eq(original_tax),
                orders::total_cents.eq(original_total),
            ))
            .execute(&mut *conn)
            .await?;

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.split",
            "order",
            &order_id.to_string(),
        )
        .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.created",
            "order",
            &child_id.to_string(),
        )
        .await?;

        Ok(SplitResult {
            original_id: order_id,
            split_order_id: child_id,
            original_status: status,
        })
    })
    .await
}

pub async fn void_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
    reason: Option<String>,
) -> Result<String, DbError> {
    conn.transaction(async move |conn| {
        let status: Option<String> = orders::table
            .filter(orders::id.eq(order_id))
            .filter(orders::tenant_id.eq(tenant_id))
            .filter(orders::branch_id.eq(branch_id))
            .select(orders::status)
            .first(&mut *conn)
            .await
            .optional()?;
        let status = status.ok_or_else(|| DbError::NotFound("order not found".to_owned()))?;
        if matches!(
            status.as_str(),
            "paid" | "refunded" | "voided" | "completed"
        ) {
            return Err(DbError::Conflict("order cannot be voided".to_owned()));
        }
        let updated = diesel::update(
            orders::table
                .filter(orders::id.eq(order_id))
                .filter(orders::tenant_id.eq(tenant_id))
                .filter(orders::branch_id.eq(branch_id))
                .filter(orders::status.ne("voided")),
        )
        .set((orders::status.eq("voided"), orders::void_reason.eq(reason)))
        .execute(&mut *conn)
        .await?;
        if updated == 0 {
            return Err(DbError::Conflict("order cannot be voided".to_owned()));
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.voided",
            "order",
            &order_id.to_string(),
        )
        .await?;
        Ok("voided".to_owned())
    })
    .await
}

pub async fn refund_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
    reason: Option<String>,
) -> Result<String, DbError> {
    conn.transaction(async move |conn| {
        let total: Option<i64> = orders::table
            .filter(orders::id.eq(order_id))
            .filter(orders::tenant_id.eq(tenant_id))
            .filter(orders::branch_id.eq(branch_id))
            .filter(orders::status.eq("paid"))
            .select(orders::total_cents)
            .first(&mut *conn)
            .await
            .optional()?;
        let total = total
            .ok_or_else(|| DbError::Conflict("only paid orders can be refunded".to_owned()))?;
        diesel::update(
            orders::table
                .filter(orders::id.eq(order_id))
                .filter(orders::tenant_id.eq(tenant_id))
                .filter(orders::branch_id.eq(branch_id))
                .filter(orders::status.eq("paid")),
        )
        .set((
            orders::status.eq("refunded"),
            orders::refund_reason.eq(reason),
        ))
        .execute(&mut *conn)
        .await?;
        for (account, direction) in [("assets:cash", "credit"), ("revenue:sales", "debit")] {
            diesel::insert_into(ledger_entries::table)
                .values((
                    ledger_entries::tenant_id.eq(tenant_id),
                    ledger_entries::branch_id.eq(branch_id),
                    ledger_entries::order_id.eq(order_id),
                    ledger_entries::account.eq(account),
                    ledger_entries::direction.eq(direction),
                    ledger_entries::amount_cents.eq(total),
                ))
                .execute(&mut *conn)
                .await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.refunded",
            "order",
            &order_id.to_string(),
        )
        .await?;
        Ok("refunded".to_owned())
    })
    .await
}

pub async fn reprint_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
) -> Result<String, DbError> {
    conn.transaction(async move |conn| {
        let exists = orders::table
            .filter(orders::id.eq(order_id))
            .filter(orders::tenant_id.eq(tenant_id))
            .filter(orders::branch_id.eq(branch_id))
            .count()
            .get_result::<i64>(&mut *conn)
            .await?;
        if exists == 0 {
            return Err(DbError::NotFound("order not found".to_owned()));
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.reprinted",
            "order",
            &order_id.to_string(),
        )
        .await?;
        Ok("reprinted".to_owned())
    })
    .await
}

pub async fn complete_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
) -> Result<String, DbError> {
    conn.transaction(async move |conn| {
        let updated = diesel::update(
            orders::table
                .filter(orders::id.eq(order_id))
                .filter(orders::tenant_id.eq(tenant_id))
                .filter(orders::branch_id.eq(branch_id))
                .filter(orders::status.eq("paid")),
        )
        .set((
            orders::status.eq("completed"),
            orders::completed_at.eq(Utc::now()),
        ))
        .execute(&mut *conn)
        .await?;
        if updated == 0 {
            return Err(DbError::Conflict(
                "only paid orders can be completed".to_owned(),
            ));
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.completed",
            "order",
            &order_id.to_string(),
        )
        .await?;
        Ok("completed".to_owned())
    })
    .await
}
