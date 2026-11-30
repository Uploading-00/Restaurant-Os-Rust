//! Kitchen queue transitions. Each transition updates the queue row and the
//! order state in one transaction with an audit entry.

use chrono::Utc;
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{kitchen_queue, orders};

pub struct QueueRow {
    pub id: Uuid,
    pub order_id: Uuid,
    pub status: String,
}

pub async fn list_queue(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    station: &str,
) -> Result<Vec<QueueRow>, DbError> {
    let station = station.to_owned();
    let rows = kitchen_queue::table
        .filter(kitchen_queue::tenant_id.eq(tenant_id))
        .filter(kitchen_queue::branch_id.eq(branch_id))
        .filter(kitchen_queue::station.eq(station))
        .select((
            kitchen_queue::id,
            kitchen_queue::order_id,
            kitchen_queue::status,
        ))
        .order(kitchen_queue::created_at.asc())
        .load::<(Uuid, Uuid, String)>(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(id, order_id, status)| QueueRow {
            id,
            order_id,
            status,
        })
        .collect())
}

pub struct Transition {
    pub queue_id: Uuid,
    pub actor_id: Uuid,
    pub from_status: &'static str,
    pub to_status: &'static str,
    pub order_from: &'static str,
    pub order_to: &'static str,
    pub audit_action: &'static str,
}

async fn transition(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    spec: Transition,
) -> Result<String, DbError> {
    let Transition {
        queue_id,
        actor_id,
        from_status,
        to_status,
        order_from,
        order_to,
        audit_action,
    } = spec;
    conn.transaction(async move |conn| {
        let order_id: Uuid = kitchen_queue::table
            .filter(kitchen_queue::id.eq(queue_id))
            .filter(kitchen_queue::tenant_id.eq(tenant_id))
            .filter(kitchen_queue::branch_id.eq(branch_id))
            .filter(kitchen_queue::status.eq(from_status))
            .select(kitchen_queue::order_id)
            .first(&mut *conn)
            .await
            .optional()?
            .ok_or_else(|| DbError::Conflict("invalid kitchen transition".to_owned()))?;

        let fired_at = to_status == "fired";
        let completed_at = to_status == "completed";
        let updated = if fired_at {
            diesel::update(kitchen_queue::table.filter(kitchen_queue::id.eq(queue_id)))
                .set((
                    kitchen_queue::status.eq(to_status),
                    kitchen_queue::fired_at.eq(Utc::now()),
                ))
                .execute(&mut *conn)
                .await?
        } else if completed_at {
            diesel::update(kitchen_queue::table.filter(kitchen_queue::id.eq(queue_id)))
                .set((
                    kitchen_queue::status.eq(to_status),
                    kitchen_queue::completed_at.eq(Utc::now()),
                ))
                .execute(&mut *conn)
                .await?
        } else {
            0
        };
        if updated == 0 {
            return Err(DbError::Conflict("invalid kitchen transition".to_owned()));
        }

        let order_updated = diesel::update(
            orders::table
                .filter(orders::id.eq(order_id))
                .filter(orders::status.eq(order_from)),
        )
        .set(orders::status.eq(order_to))
        .execute(&mut *conn)
        .await?;
        if order_updated == 0 {
            return Err(DbError::Conflict("invalid order state".to_owned()));
        }

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            audit_action,
            "kitchen_queue",
            &queue_id.to_string(),
        )
        .await?;
        Ok(to_status.to_owned())
    })
    .await
}

pub async fn fire(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    queue_id: Uuid,
) -> Result<String, DbError> {
    transition(
        conn,
        tenant_id,
        branch_id,
        Transition {
            queue_id,
            actor_id,
            from_status: "queued",
            to_status: "fired",
            order_from: "submitted",
            order_to: "preparing",
            audit_action: "kitchen.fired",
        },
    )
    .await
}

pub async fn complete(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    queue_id: Uuid,
) -> Result<String, DbError> {
    transition(
        conn,
        tenant_id,
        branch_id,
        Transition {
            queue_id,
            actor_id,
            from_status: "fired",
            to_status: "completed",
            order_from: "preparing",
            order_to: "ready",
            audit_action: "kitchen.completed",
        },
    )
    .await
}

// ---------------------------------------------------------------------------
// P4.1 — line-level KDS tickets, device registry and ready recall.
// ---------------------------------------------------------------------------

/// One ticket inside a station feed. `line_id` is NULL for legacy
/// order-level rows created before P4.1.
#[derive(Debug, Clone, Serialize)]
pub struct LineTicket {
    pub id: Uuid,
    pub order_id: Uuid,
    pub line_id: Option<Uuid>,
    pub name: String,
    pub quantity: i32,
    pub status: String,
    pub station: String,
    pub created_at: DateTime<Utc>,
    pub fired_at: Option<DateTime<Utc>>,
    pub ready_at: Option<DateTime<Utc>>,
}

fn ticket_row(
    row: (
        Uuid,
        Uuid,
        Option<Uuid>,
        Option<String>,
        Option<i32>,
        String,
        String,
        DateTime<Utc>,
        Option<DateTime<Utc>>,
        Option<DateTime<Utc>>,
    ),
) -> LineTicket {
    let (id, order_id, line_id, name, quantity, status, station, created_at, fired_at, ready_at) =
        row;
    LineTicket {
        id,
        order_id,
        line_id,
        name: name.unwrap_or_else(|| "item".to_owned()),
        quantity: quantity.unwrap_or(1),
        status,
        station,
        created_at,
        fired_at,
        ready_at,
    }
}

const TICKET_SELECT: (
    kitchen_queue::columns::id,
    kitchen_queue::columns::order_id,
    kitchen_queue::columns::line_id,
    kitchen_queue::columns::name_snapshot,
    kitchen_queue::columns::quantity,
    kitchen_queue::columns::status,
    kitchen_queue::columns::station,
    kitchen_queue::columns::created_at,
    kitchen_queue::columns::fired_at,
    kitchen_queue::columns::ready_at,
) = (
    kitchen_queue::id,
    kitchen_queue::order_id,
    kitchen_queue::line_id,
    kitchen_queue::name_snapshot,
    kitchen_queue::quantity,
    kitchen_queue::status,
    kitchen_queue::station,
    kitchen_queue::created_at,
    kitchen_queue::fired_at,
    kitchen_queue::ready_at,
);

type TicketRow = (
    Uuid,
    Uuid,
    Option<Uuid>,
    Option<String>,
    Option<i32>,
    String,
    String,
    DateTime<Utc>,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
);

/// Live tickets (queued/fired/recalled) for the given stations, oldest first.
/// An empty `stations` list means "all stations" (single-screen KDS).
pub async fn list_tickets(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    stations: &[String],
) -> Result<Vec<LineTicket>, DbError> {
    let mut query = kitchen_queue::table
        .filter(kitchen_queue::tenant_id.eq(tenant_id))
        .filter(kitchen_queue::branch_id.eq(branch_id))
        .filter(kitchen_queue::status.ne("completed"))
        .select(TICKET_SELECT)
        .order(kitchen_queue::created_at.asc())
        .into_boxed();
    if !stations.is_empty() {
        query = query.filter(kitchen_queue::station.eq_any(stations));
    }
    let rows = query.load::<TicketRow>(conn).await?;
    Ok(rows.into_iter().map(ticket_row).collect())
}

/// All tickets (including completed) for one order, for `/kds/orders/{id}`.
pub async fn list_order_tickets(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    order_id: Uuid,
) -> Result<Vec<LineTicket>, DbError> {
    let rows = kitchen_queue::table
        .filter(kitchen_queue::tenant_id.eq(tenant_id))
        .filter(kitchen_queue::branch_id.eq(branch_id))
        .filter(kitchen_queue::order_id.eq(order_id))
        .select(TICKET_SELECT)
        .order(kitchen_queue::created_at.asc())
        .load::<TicketRow>(conn)
        .await?;
    Ok(rows.into_iter().map(ticket_row).collect())
}

/// Fire every queued ticket of an order (or of one station when `station` is
/// Some). Order goes submitted → preparing. Idempotent: zero live-queued rows
/// leaves the order untouched when it is already past `submitted`.
pub async fn fire_order(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
    station: Option<&str>,
) -> Result<usize, DbError> {
    conn.transaction(async move |conn| {
        let status: String = orders::table
            .filter(orders::id.eq(order_id))
            .filter(orders::tenant_id.eq(tenant_id))
            .filter(orders::branch_id.eq(branch_id))
            .select(orders::status)
            .first(&mut *conn)
            .await
            .optional()?
            .ok_or_else(|| DbError::NotFound("order not found".to_owned()))?;
        if !matches!(status.as_str(), "submitted" | "preparing") {
            return Err(DbError::Conflict(format!(
                "cannot fire tickets for a {status} order"
            )));
        }

        let mut query = diesel::update(
            kitchen_queue::table
                .filter(kitchen_queue::order_id.eq(order_id))
                .filter(kitchen_queue::status.eq("queued")),
        )
        .set((
            kitchen_queue::status.eq("fired"),
            kitchen_queue::fired_at.eq(Utc::now()),
        ))
        .into_boxed();
        if let Some(station) = station {
            query = query.filter(kitchen_queue::station.eq(station));
        }
        let updated = query.execute(&mut *conn).await?;

        if status == "submitted" && updated > 0 {
            diesel::update(
                orders::table
                    .filter(orders::id.eq(order_id))
                    .filter(orders::status.eq("submitted")),
            )
            .set(orders::status.eq("preparing"))
            .execute(&mut *conn)
            .await?;
        }

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "kitchen.fired",
            "order",
            &order_id.to_string(),
        )
        .await?;
        Ok(updated)
    })
    .await
}

/// Bump one ticket: queued or fired → completed with `ready_at`. When it was
/// the last unfinished ticket of the order, the order becomes `ready`.
pub async fn bump_ticket(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    ticket_id: Uuid,
) -> Result<LineTicket, DbError> {
    conn.transaction(async move |conn| {
        let row = kitchen_queue::table
            .filter(kitchen_queue::id.eq(ticket_id))
            .filter(kitchen_queue::tenant_id.eq(tenant_id))
            .filter(kitchen_queue::branch_id.eq(branch_id))
            .filter(kitchen_queue::status.ne("completed"))
            .select(TICKET_SELECT)
            .first::<TicketRow>(&mut *conn)
            .await
            .optional()?
            .ok_or_else(|| DbError::Conflict("ticket not bumpable".to_owned()))?;
        let order_id = row.1;
        let was_queued = row.5 == "queued";

        let now = Utc::now();
        let updated = diesel::update(kitchen_queue::table.filter(kitchen_queue::id.eq(ticket_id)))
            .set((
                kitchen_queue::status.eq("completed"),
                kitchen_queue::ready_at.eq(now),
                kitchen_queue::completed_at.eq(now),
                kitchen_queue::fired_at.eq(if was_queued { Some(now) } else { row.8 }),
            ))
            .execute(&mut *conn)
            .await?;
        if updated == 0 {
            return Err(DbError::Conflict("ticket not bumpable".to_owned()));
        }

        let remaining: i64 = kitchen_queue::table
            .filter(kitchen_queue::order_id.eq(order_id))
            .filter(kitchen_queue::status.ne("completed"))
            .count()
            .get_result(&mut *conn)
            .await?;
        if remaining == 0 {
            // Legacy order-level flows may have driven the order past
            // `preparing`; only advance when still cooking.
            diesel::update(
                orders::table
                    .filter(orders::id.eq(order_id))
                    .filter(orders::status.eq("preparing")),
            )
            .set(orders::status.eq("ready"))
            .execute(&mut *conn)
            .await?;
        }

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "kitchen.bumped",
            "kitchen_queue",
            &ticket_id.to_string(),
        )
        .await?;

        let _ = was_queued;
        Ok(ticket_row((
            row.0,
            row.1,
            row.2,
            row.3,
            row.4,
            "completed".to_owned(),
            row.6,
            row.7,
            row.8.or(Some(now)),
            Some(now),
        )))
    })
    .await
}

/// Recall a bumped ticket back to `fired` (or `queued` when never fired) and
/// pull the order back to `preparing`.
pub async fn recall_ticket(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    ticket_id: Uuid,
) -> Result<LineTicket, DbError> {
    conn.transaction(async move |conn| {
        let row = kitchen_queue::table
            .filter(kitchen_queue::id.eq(ticket_id))
            .filter(kitchen_queue::tenant_id.eq(tenant_id))
            .filter(kitchen_queue::branch_id.eq(branch_id))
            .filter(kitchen_queue::status.eq("completed"))
            .select(TICKET_SELECT)
            .first::<TicketRow>(&mut *conn)
            .await
            .optional()?
            .ok_or_else(|| DbError::Conflict("ticket not recallable".to_owned()))?;
        let order_id = row.1;
        let to_status = if row.8.is_some() { "fired" } else { "queued" };

        let updated = diesel::update(kitchen_queue::table.filter(kitchen_queue::id.eq(ticket_id)))
            .set((
                kitchen_queue::status.eq(to_status),
                kitchen_queue::ready_at.eq(None::<DateTime<Utc>>),
                kitchen_queue::completed_at.eq(None::<DateTime<Utc>>),
            ))
            .execute(&mut *conn)
            .await?;
        if updated == 0 {
            return Err(DbError::Conflict("ticket not recallable".to_owned()));
        }

        // A recalled ticket drags a ready order back into preparation.
        diesel::update(
            orders::table
                .filter(orders::id.eq(order_id))
                .filter(orders::status.eq("ready")),
        )
        .set(orders::status.eq("preparing"))
        .execute(&mut *conn)
        .await?;

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "kitchen.recalled",
            "kitchen_queue",
            &ticket_id.to_string(),
        )
        .await?;

        Ok(ticket_row((
            row.0,
            row.1,
            row.2,
            row.3,
            row.4,
            to_status.to_owned(),
            row.6,
            row.7,
            row.8,
            None,
        )))
    })
    .await
}

/// Edit a live ticket's snapshot (rename / quantity change from the KDS).
pub async fn edit_ticket(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    ticket_id: Uuid,
    name: Option<&str>,
    quantity: Option<i32>,
) -> Result<LineTicket, DbError> {
    if quantity.is_some_and(|q| q < 1) {
        return Err(DbError::Conflict(
            "ticket quantity must be positive".to_owned(),
        ));
    }
    if name.is_none() && quantity.is_none() {
        return Err(DbError::BadRequest("nothing to edit".to_owned()));
    }
    conn.transaction(async move |conn| {
        let row = kitchen_queue::table
            .filter(kitchen_queue::id.eq(ticket_id))
            .filter(kitchen_queue::tenant_id.eq(tenant_id))
            .filter(kitchen_queue::branch_id.eq(branch_id))
            .filter(kitchen_queue::status.ne("completed"))
            .select(TICKET_SELECT)
            .first::<TicketRow>(&mut *conn)
            .await
            .optional()?
            .ok_or_else(|| DbError::NotFound("live ticket not found".to_owned()))?;

        let new_name = name.map(str::to_owned).or(row.3.clone());
        let new_quantity = quantity.or(row.4);
        diesel::update(kitchen_queue::table.filter(kitchen_queue::id.eq(ticket_id)))
            .set((
                kitchen_queue::name_snapshot.eq(new_name),
                kitchen_queue::quantity.eq(new_quantity),
            ))
            .execute(&mut *conn)
            .await?;

        // Keep the order line in sync when this ticket maps to one.
        if let Some(line_id) = row.2 {
            let mut line_update =
                diesel::update(order_items::table.filter(order_items::id.eq(line_id))).into_boxed();
            if let Some(quantity) = new_quantity {
                line_update = line_update.set(order_items::quantity.eq(quantity));
            }
            line_update.execute(&mut *conn).await?;
        }

        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "kitchen.line_edited",
            "kitchen_queue",
            &ticket_id.to_string(),
        )
        .await?;

        Ok(ticket_row((
            row.0,
            row.1,
            row.2,
            new_name,
            new_quantity,
            row.5,
            row.6,
            row.7,
            row.8,
            row.9,
        )))
    })
    .await
}

/// Void every live ticket of an order (used when the order itself is voided
/// or its lines moved by a split).
pub async fn void_order_tickets(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    order_id: Uuid,
) -> Result<usize, DbError> {
    let updated = diesel::update(
        kitchen_queue::table
            .filter(kitchen_queue::tenant_id.eq(tenant_id))
            .filter(kitchen_queue::branch_id.eq(branch_id))
            .filter(kitchen_queue::order_id.eq(order_id))
            .filter(kitchen_queue::status.ne("completed")),
    )
    .set((
        kitchen_queue::status.eq("completed"),
        kitchen_queue::ready_at.eq(Utc::now()),
        kitchen_queue::completed_at.eq(Utc::now()),
    ))
    .execute(conn)
    .await?;
    if updated > 0 {
        super::insert_audit(
            conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "kitchen.voided",
            "order",
            &order_id.to_string(),
        )
        .await?;
    }
    Ok(updated)
}

// ----------------------------- device registry -----------------------------

#[derive(Debug, Clone, Serialize)]
pub struct KdsDevice {
    pub id: Uuid,
    pub name: String,
    pub stations: Vec<String>,
    pub fullscreen: bool,
    pub sound_enabled: bool,
    pub last_seen_at: Option<DateTime<Utc>>,
}

const DEVICE_SELECT: (
    kds_devices::columns::id,
    kds_devices::columns::name,
    kds_devices::columns::stations,
    kds_devices::columns::fullscreen,
    kds_devices::columns::sound_enabled,
    kds_devices::columns::last_seen_at,
) = (
    kds_devices::id,
    kds_devices::name,
    kds_devices::stations,
    kds_devices::fullscreen,
    kds_devices::sound_enabled,
    kds_devices::last_seen_at,
);

type DeviceRow = (Uuid, String, Vec<String>, bool, bool, Option<DateTime<Utc>>);

fn upsert_device(
    id: Uuid,
    tenant_id: Uuid,
    branch_id: Uuid,
    name: &str,
    stations: &[String],
    fullscreen: bool,
    sound_enabled: bool,
) -> diesel::insert_into::Values<kds_devices::all_columns> {
    diesel::insert_into(kds_devices::table).values((
        kds_devices::id.eq(id),
        kds_devices::tenant_id.eq(tenant_id),
        kds_devices::branch_id.eq(branch_id),
        kds_devices::name.eq(name),
        kds_devices::stations.eq(stations),
        kds_devices::fullscreen.eq(fullscreen),
        kds_devices::sound_enabled.eq(sound_enabled),
        kds_devices::last_seen_at.eq(Utc::now()),
    ))
}

/// Register (or re-register) a KDS screen. Keyed by (tenant, branch, name):
/// re-registering the same name updates config and refreshes `last_seen_at`,
/// keeping the device id stable across restarts.
pub async fn register_device(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    name: &str,
    stations: &[String],
    fullscreen: bool,
    sound_enabled: bool,
) -> Result<KdsDevice, DbError> {
    let existing: Option<(Uuid,)> = kds_devices::table
        .filter(kds_devices::tenant_id.eq(tenant_id))
        .filter(kds_devices::branch_id.eq(branch_id))
        .filter(kds_devices::name.eq(name))
        .select(kds_devices::id)
        .first(&mut *conn)
        .await
        .optional()?;
    let id = existing.map_or_else(Uuid::new_v4, |row| row.0);

    let row = upsert_device(id, tenant_id, branch_id, name, stations, fullscreen, sound_enabled)
        .on_conflict(kds_devices::id)
        .do_update()
        .set((
            kds_devices::stations.eq(stations),
            kds_devices::fullscreen.eq(fullscreen),
            kds_devices::sound_enabled.eq(sound_enabled),
            kds_devices::last_seen_at.eq(Utc::now()),
            kds_devices::updated_at.eq(Utc::now()),
        ))
        .return_value(DEVICE_SELECT)
        .get_result::<DeviceRow>(conn)
        .await?;

    super::insert_audit(
        conn,
        tenant_id,
        branch_id,
        Some(actor_id),
        "kds.device_registered",
        "kds_device",
        &id.to_string(),
    )
    .await?;

    Ok(KdsDevice {
        id: row.0,
        name: row.1,
        stations: row.2,
        fullscreen: row.3,
        sound_enabled: row.4,
        last_seen_at: row.5,
    })
}

/// Heartbeat: touch `last_seen_at`. Unknown devices are reported as missing so
/// the client knows it must re-register.
pub async fn heartbeat_device(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    device_id: Uuid,
) -> Result<Option<DateTime<Utc>>, DbError> {
    let updated = diesel::update(
        kds_devices::table
            .filter(kds_devices::id.eq(device_id))
            .filter(kds_devices::tenant_id.eq(tenant_id))
            .filter(kds_devices::branch_id.eq(branch_id)),
    )
    .set((
        kds_devices::last_seen_at.eq(Utc::now()),
        kds_devices::updated_at.eq(Utc::now()),
    ))
    .execute(conn)
    .await?;
    if updated == 0 {
        return Ok(None);
    }
    Ok(Some(Utc::now()))
}

pub async fn list_devices(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
) -> Result<Vec<KdsDevice>, DbError> {
    let rows = kds_devices::table
        .filter(kds_devices::tenant_id.eq(tenant_id))
        .filter(kds_devices::branch_id.eq(branch_id))
        .select(DEVICE_SELECT)
        .order(kds_devices::name.asc())
        .load::<DeviceRow>(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| KdsDevice {
            id: row.0,
            name: row.1,
            stations: row.2,
            fullscreen: row.3,
            sound_enabled: row.4,
            last_seen_at: row.5,
        })
        .collect())
}
