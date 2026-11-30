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
