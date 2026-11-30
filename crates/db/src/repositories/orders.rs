//! Order creation, submission and state transitions.

use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{items, kitchen_queue, order_items, orders, restaurants, stations};

pub struct PricedLine {
    pub item_id: Uuid,
    pub name_snapshot: String,
    pub unit_price_cents: i64,
    pub quantity: i32,
    pub line_total_cents: i64,
}

pub struct NewOrder {
    pub lines: Vec<PricedLine>,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
    pub tax_rate_bps: i32,
    pub idempotency_key: Option<String>,
}

pub struct CreatedOrder {
    pub id: Uuid,
    pub status: String,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
}

/// Persist the order and its price snapshot atomically with an audit row.
pub async fn create_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    new_order: NewOrder,
) -> Result<CreatedOrder, DbError> {
    conn.transaction(async move |conn| {
        if let Some(key) = new_order.idempotency_key.as_deref()
            && let Some(existing) =
                find_order_by_idempotency_key(&mut *conn, tenant_id, branch_id, key).await?
        {
            return Ok(existing);
        }
        let id = Uuid::new_v4();
        diesel::insert_into(orders::table)
            .values((
                orders::id.eq(id),
                orders::tenant_id.eq(tenant_id),
                orders::branch_id.eq(branch_id),
                orders::status.eq("draft"),
                orders::subtotal_cents.eq(new_order.subtotal_cents),
                orders::tax_cents.eq(new_order.tax_cents),
                orders::total_cents.eq(new_order.total_cents),
                orders::tax_rate_bps.eq(new_order.tax_rate_bps),
                orders::created_by.eq(actor_id),
                orders::idempotency_key.eq(new_order.idempotency_key),
            ))
            .execute(&mut *conn)
            .await?;

        for line in &new_order.lines {
            diesel::insert_into(order_items::table)
                .values((
                    order_items::id.eq(Uuid::new_v4()),
                    order_items::order_id.eq(id),
                    order_items::item_id.eq(line.item_id),
                    order_items::name_snapshot.eq(&line.name_snapshot),
                    order_items::unit_price_cents.eq(line.unit_price_cents),
                    order_items::quantity.eq(line.quantity),
                    order_items::line_total_cents.eq(line.line_total_cents),
                ))
                .execute(&mut *conn)
                .await?;
        }

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.created",
            "order",
            &id.to_string(),
        )
        .await?;

        Ok(CreatedOrder {
            id,
            status: "draft".to_owned(),
            subtotal_cents: new_order.subtotal_cents,
            tax_cents: new_order.tax_cents,
            total_cents: new_order.total_cents,
        })
    })
    .await
}

/// Move `draft -> submitted` and enqueue every line for the kitchen. A
/// conditional UPDATE makes a repeated submit fail with a conflict.
pub async fn submit_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
) -> Result<(), DbError> {
    conn.transaction(async move |conn| {
        let updated = diesel::update(
            orders::table
                .filter(orders::id.eq(order_id))
                .filter(orders::tenant_id.eq(tenant_id))
                .filter(orders::branch_id.eq(branch_id))
                .filter(orders::status.eq("draft")),
        )
        .set(orders::status.eq("submitted"))
        .execute(&mut *conn)
        .await?;
        if updated == 0 {
            return Err(DbError::Conflict("order is not in draft state".to_owned()));
        }

        // P4.1: one line-level ticket per order line, carrying the item name,
        // quantity and station snapshot so the KDS never re-reads the catalog.
        let lines = order_items::table
            .filter(order_items::order_id.eq(order_id))
            .left_join(items.on(items.id.eq(order_items::item_id)))
            .left_join(stations.on(stations.id.eq(items::station_id.nullable())))
            .select((
                order_items::id,
                order_items::name_snapshot,
                order_items::quantity,
                stations.name.nullable(),
            ))
            .load::<(Uuid, String, i32, Option<String>)>(&mut *conn)
            .await?;
        for (line_id, name_snapshot, quantity, station) in lines {
            diesel::insert_into(kitchen_queue::table)
                .values((
                    kitchen_queue::id.eq(Uuid::new_v4()),
                    kitchen_queue::tenant_id.eq(tenant_id),
                    kitchen_queue::branch_id.eq(branch_id),
                    kitchen_queue::order_id.eq(order_id),
                    kitchen_queue::station.eq(station.unwrap_or_else(|| "main".to_owned())),
                    kitchen_queue::line_id.eq(line_id),
                    kitchen_queue::name_snapshot.eq(name_snapshot),
                    kitchen_queue::quantity.eq(quantity),
                ))
                .execute(&mut *conn)
                .await?;
        }

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "orders.submitted",
            "order",
            &order_id.to_string(),
        )
        .await?;
        Ok(())
    })
    .await
}

pub struct OrderDetail {
    pub id: Uuid,
    pub status: String,
    pub subtotal_cents: i64,
    pub tax_cents: i64,
    pub total_cents: i64,
}

pub async fn find_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    order_id: Uuid,
) -> Result<Option<OrderDetail>, DbError> {
    orders::table
        .filter(orders::id.eq(order_id))
        .filter(orders::tenant_id.eq(tenant_id))
        .filter(orders::branch_id.eq(branch_id))
        .select((
            orders::id,
            orders::status,
            orders::subtotal_cents,
            orders::tax_cents,
            orders::total_cents,
        ))
        .first::<(Uuid, String, i64, i64, i64)>(conn)
        .await
        .optional()
        .map_err(DbError::from)
        .map(|row| {
            row.map(
                |(id, status, subtotal_cents, tax_cents, total_cents)| OrderDetail {
                    id,
                    status,
                    subtotal_cents,
                    tax_cents,
                    total_cents,
                },
            )
        })
}

pub async fn find_order_by_idempotency_key(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    idempotency_key: &str,
) -> Result<Option<CreatedOrder>, DbError> {
    orders::table
        .filter(orders::tenant_id.eq(tenant_id))
        .filter(orders::branch_id.eq(branch_id))
        .filter(orders::idempotency_key.eq(idempotency_key))
        .select((
            orders::id,
            orders::status,
            orders::subtotal_cents,
            orders::tax_cents,
            orders::total_cents,
        ))
        .first::<(Uuid, String, i64, i64, i64)>(&mut *conn)
        .await
        .optional()
        .map_err(DbError::from)
        .map(|row| {
            row.map(
                |(id, status, subtotal_cents, tax_cents, total_cents)| CreatedOrder {
                    id,
                    status,
                    subtotal_cents,
                    tax_cents,
                    total_cents,
                },
            )
        })
}

pub async fn list_orders(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
) -> Result<Vec<OrderDetail>, DbError> {
    let rows = orders::table
        .filter(orders::tenant_id.eq(tenant_id))
        .filter(orders::branch_id.eq(branch_id))
        .order_by((orders::created_at.desc(), orders::id.asc()))
        .select((
            orders::id,
            orders::status,
            orders::subtotal_cents,
            orders::tax_cents,
            orders::total_cents,
        ))
        .load::<(Uuid, String, i64, i64, i64)>(&mut *conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, status, subtotal_cents, tax_cents, total_cents)| OrderDetail {
                id,
                status,
                subtotal_cents,
                tax_cents,
                total_cents,
            },
        )
        .collect())
}

/// Read the configured tax rate for this tenant.
pub async fn tax_rate_bps(conn: &mut AsyncPgConnection, tenant_id: Uuid) -> Result<i32, DbError> {
    restaurants::table
        .filter(restaurants::id.eq(tenant_id))
        .select(restaurants::tax_rate_bps)
        .first::<i32>(conn)
        .await
        .map_err(DbError::from)
}

/// Load a line's current name and price for the price snapshot.
pub async fn item_snapshot(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    item_id: Uuid,
) -> Result<Option<(String, i64)>, DbError> {
    items::table
        .filter(items::id.eq(item_id))
        .filter(items::tenant_id.eq(tenant_id))
        .filter(items::branch_id.eq(branch_id))
        .filter(items::active.eq(true))
        .select((items::name, items::price_cents))
        .first::<(String, i64)>(conn)
        .await
        .optional()
        .map_err(DbError::from)
}
