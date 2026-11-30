//! Catalog reads and writes, scoped by tenant and branch. P2.1 adds bilingual
//! names, position, archived flags, availability, item tax rates and stations.

use chrono::Utc;
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{categories, items, stations};

#[derive(Debug)]
pub struct CategoryRow {
    pub id: Uuid,
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub position: i32,
    pub archived: bool,
}

#[derive(Debug, Default)]
pub struct NewCategory {
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub position: i32,
}

#[derive(Debug, Default)]
pub struct UpdateCategory {
    pub name: Option<String>,
    /// `Some(None)` clears the value; `Some(Some(x))` sets it.
    pub name_ar: Option<Option<String>>,
    pub name_fr: Option<Option<String>>,
    pub position: Option<i32>,
}

#[derive(Debug)]
pub struct StationRow {
    pub id: Uuid,
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub archived: bool,
}

#[derive(Debug, Default)]
pub struct NewStation {
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
}

#[derive(Debug, Default)]
pub struct UpdateStation {
    pub name: Option<String>,
    pub name_ar: Option<Option<String>>,
    pub name_fr: Option<Option<String>>,
}

#[derive(Debug)]
pub struct ItemRow {
    pub id: Uuid,
    pub category_id: Option<Uuid>,
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub price_cents: i64,
    pub tax_rate_bps: i32,
    pub station_id: Option<Uuid>,
    pub available: bool,
    pub archived: bool,
}

#[derive(Debug, Default)]
pub struct NewItem {
    pub category_id: Option<Uuid>,
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub price_cents: i64,
    pub tax_rate_bps: i32,
    pub station_id: Option<Uuid>,
    /// `None`/`Some(true)` → available; `Some(false)` → hidden from POS.
    pub available: Option<bool>,
}

#[derive(Debug, Default)]
pub struct UpdateItem {
    pub name: Option<String>,
    pub name_ar: Option<Option<String>>,
    pub name_fr: Option<Option<String>>,
    pub category_id: Option<Uuid>,
    pub price_cents: Option<i64>,
    pub tax_rate_bps: Option<i32>,
    /// `Some(None)` clears the station; `Some(Some(id))` assigns it.
    pub station_id: Option<Option<Uuid>>,
    pub available: Option<bool>,
}

const CATEGORY_COLUMNS: (
    categories::id,
    categories::name,
    categories::name_ar,
    categories::name_fr,
    categories::position,
    categories::archived,
) = (
    categories::id,
    categories::name,
    categories::name_ar,
    categories::name_fr,
    categories::position,
    categories::archived,
);

type CategoryTuple = (Uuid, String, Option<String>, Option<String>, i32, bool);

fn category_row((id, name, name_ar, name_fr, position, archived): CategoryTuple) -> CategoryRow {
    CategoryRow {
        id,
        name,
        name_ar,
        name_fr,
        position,
        archived,
    }
}

const ITEM_COLUMNS: (
    items::id,
    items::category_id,
    items::name,
    items::name_ar,
    items::name_fr,
    items::price_cents,
    items::tax_rate_bps,
    items::station_id,
    items::available,
    items::archived,
) = (
    items::id,
    items::category_id,
    items::name,
    items::name_ar,
    items::name_fr,
    items::price_cents,
    items::tax_rate_bps,
    items::station_id,
    items::available,
    items::archived,
);

type ItemTuple = (
    Uuid,
    Option<Uuid>,
    String,
    Option<String>,
    Option<String>,
    i64,
    i32,
    Option<Uuid>,
    bool,
    bool,
);

fn item_row(
    (
        id,
        category_id,
        name,
        name_ar,
        name_fr,
        price_cents,
        tax_rate_bps,
        station_id,
        available,
        archived,
    ): ItemTuple,
) -> ItemRow {
    ItemRow {
        id,
        category_id,
        name,
        name_ar,
        name_fr,
        price_cents,
        tax_rate_bps,
        station_id,
        available,
        archived,
    }
}

fn station_row(
    (id, name, name_ar, name_fr, archived): (Uuid, String, Option<String>, Option<String>, bool),
) -> StationRow {
    StationRow {
        id,
        name,
        name_ar,
        name_fr,
        archived,
    }
}

// ---------------------------------------------------------------- categories

pub async fn create_category(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    input: NewCategory,
) -> Result<CategoryRow, DbError> {
    conn.transaction(async move |conn| {
        let id = Uuid::new_v4();
        let row = diesel::insert_into(categories::table)
            .values((
                categories::id.eq(id),
                categories::tenant_id.eq(tenant_id),
                categories::branch_id.eq(branch_id),
                categories::name.eq(&input.name),
                categories::name_ar.eq(&input.name_ar),
                categories::name_fr.eq(&input.name_fr),
                categories::position.eq(input.position),
            ))
            .returning(CATEGORY_COLUMNS)
            .get_result::<CategoryTuple>(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.category_created",
            "category",
            &id.to_string(),
        )
        .await?;
        Ok(category_row(row))
    })
    .await
}

async fn load_category(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<CategoryRow, DbError> {
    let row = categories::table
        .filter(categories::id.eq(id))
        .filter(categories::tenant_id.eq(tenant_id))
        .filter(categories::branch_id.eq(branch_id))
        .select(CATEGORY_COLUMNS)
        .first::<CategoryTuple>(conn)
        .await
        .optional()?
        .ok_or(DbError::NotFound("category not found".to_owned()))?;
    Ok(category_row(row))
}

pub async fn get_category(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<CategoryRow, DbError> {
    load_category(conn, tenant_id, branch_id, id).await
}

pub async fn list_categories(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    include_archived: bool,
) -> Result<Vec<CategoryRow>, DbError> {
    let mut query = categories::table
        .filter(categories::tenant_id.eq(tenant_id))
        .filter(categories::branch_id.eq(branch_id))
        .into_boxed();
    if !include_archived {
        query = query.filter(categories::archived.eq(false));
    }
    let rows = query
        .select(CATEGORY_COLUMNS)
        .order((categories::position.asc(), categories::name.asc()))
        .load::<CategoryTuple>(conn)
        .await?;
    Ok(rows.into_iter().map(category_row).collect())
}

pub async fn update_category(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
    changes: UpdateCategory,
) -> Result<CategoryRow, DbError> {
    conn.transaction(async move |conn| {
        load_category(conn, tenant_id, branch_id, id).await?;
        let mut touch = false;
        if let Some(name) = changes.name.as_ref() {
            diesel::update(categories::table.filter(categories::id.eq(id)))
                .set(categories::name.eq(name))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_ar) = changes.name_ar.clone() {
            diesel::update(categories::table.filter(categories::id.eq(id)))
                .set(categories::name_ar.eq(name_ar))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_fr) = changes.name_fr.clone() {
            diesel::update(categories::table.filter(categories::id.eq(id)))
                .set(categories::name_fr.eq(name_fr))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(position) = changes.position {
            diesel::update(categories::table.filter(categories::id.eq(id)))
                .set(categories::position.eq(position))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if touch {
            diesel::update(categories::table.filter(categories::id.eq(id)))
                .set(categories::updated_at.eq(Utc::now()))
                .execute(&mut *conn)
                .await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.category_updated",
            "category",
            &id.to_string(),
        )
        .await?;
        load_category(conn, tenant_id, branch_id, id).await
    })
    .await
}

pub async fn archive_category(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
) -> Result<CategoryRow, DbError> {
    conn.transaction(async move |conn| {
        load_category(conn, tenant_id, branch_id, id).await?;
        diesel::update(categories::table.filter(categories::id.eq(id)))
            .set((
                categories::archived.eq(true),
                categories::updated_at.eq(Utc::now()),
            ))
            .execute(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.category_archived",
            "category",
            &id.to_string(),
        )
        .await?;
        load_category(conn, tenant_id, branch_id, id).await
    })
    .await
}

// ------------------------------------------------------------------ stations

const STATION_COLUMNS: (
    stations::id,
    stations::name,
    stations::name_ar,
    stations::name_fr,
    stations::archived,
) = (
    stations::id,
    stations::name,
    stations::name_ar,
    stations::name_fr,
    stations::archived,
);

async fn load_station(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<StationRow, DbError> {
    let row: (Uuid, String, Option<String>, Option<String>, bool) = stations::table
        .filter(stations::id.eq(id))
        .filter(stations::tenant_id.eq(tenant_id))
        .filter(stations::branch_id.eq(branch_id))
        .select(STATION_COLUMNS)
        .first(conn)
        .await
        .optional()?
        .ok_or(DbError::NotFound("station not found".to_owned()))?;
    Ok(station_row(row))
}

pub async fn create_station(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    input: NewStation,
) -> Result<StationRow, DbError> {
    conn.transaction(async move |conn| {
        let id = Uuid::new_v4();
        let row = diesel::insert_into(stations::table)
            .values((
                stations::id.eq(id),
                stations::tenant_id.eq(tenant_id),
                stations::branch_id.eq(branch_id),
                stations::name.eq(&input.name),
                stations::name_ar.eq(&input.name_ar),
                stations::name_fr.eq(&input.name_fr),
            ))
            .returning(STATION_COLUMNS)
            .get_result(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.station_created",
            "station",
            &id.to_string(),
        )
        .await?;
        Ok(station_row(row))
    })
    .await
}

pub async fn list_stations(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    include_archived: bool,
) -> Result<Vec<StationRow>, DbError> {
    let mut query = stations::table
        .filter(stations::tenant_id.eq(tenant_id))
        .filter(stations::branch_id.eq(branch_id))
        .into_boxed();
    if !include_archived {
        query = query.filter(stations::archived.eq(false));
    }
    let rows = query
        .select(STATION_COLUMNS)
        .order(stations::name.asc())
        .load::<(Uuid, String, Option<String>, Option<String>, bool)>(conn)
        .await?;
    Ok(rows.into_iter().map(station_row).collect())
}

pub async fn update_station(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
    changes: UpdateStation,
) -> Result<StationRow, DbError> {
    conn.transaction(async move |conn| {
        load_station(conn, tenant_id, branch_id, id).await?;
        if let Some(name) = changes.name.as_ref() {
            diesel::update(stations::table.filter(stations::id.eq(id)))
                .set(stations::name.eq(name))
                .execute(&mut *conn)
                .await?;
        }
        if let Some(name_ar) = changes.name_ar.clone() {
            diesel::update(stations::table.filter(stations::id.eq(id)))
                .set(stations::name_ar.eq(name_ar))
                .execute(&mut *conn)
                .await?;
        }
        if let Some(name_fr) = changes.name_fr.clone() {
            diesel::update(stations::table.filter(stations::id.eq(id)))
                .set(stations::name_fr.eq(name_fr))
                .execute(&mut *conn)
                .await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.station_updated",
            "station",
            &id.to_string(),
        )
        .await?;
        load_station(conn, tenant_id, branch_id, id).await
    })
    .await
}

pub async fn archive_station(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
) -> Result<StationRow, DbError> {
    conn.transaction(async move |conn| {
        load_station(conn, tenant_id, branch_id, id).await?;
        let row = diesel::update(stations::table.filter(stations::id.eq(id)))
            .set(stations::archived.eq(true))
            .returning(STATION_COLUMNS)
            .get_result(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.station_archived",
            "station",
            &id.to_string(),
        )
        .await?;
        Ok(station_row(row))
    })
    .await
}

// --------------------------------------------------------------------- items

async fn ensure_reference_exists(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    category_id: Option<Uuid>,
    station_id: Option<Uuid>,
) -> Result<(), DbError> {
    if let Some(category_id) = category_id {
        let exists = categories::table
            .filter(categories::id.eq(category_id))
            .filter(categories::tenant_id.eq(tenant_id))
            .filter(categories::branch_id.eq(branch_id))
            .select(categories::id)
            .first::<Uuid>(conn)
            .await
            .optional()?;
        if exists.is_none() {
            return Err(DbError::NotFound("category not found".to_owned()));
        }
    }
    if let Some(station_id) = station_id {
        let exists = stations::table
            .filter(stations::id.eq(station_id))
            .filter(stations::tenant_id.eq(tenant_id))
            .filter(stations::branch_id.eq(branch_id))
            .select(stations::id)
            .first::<Uuid>(conn)
            .await
            .optional()?;
        if exists.is_none() {
            return Err(DbError::NotFound("station not found".to_owned()));
        }
    }
    Ok(())
}

pub async fn create_item(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    input: NewItem,
) -> Result<ItemRow, DbError> {
    conn.transaction(async move |conn| {
        ensure_reference_exists(
            conn,
            tenant_id,
            branch_id,
            input.category_id,
            input.station_id,
        )
        .await?;
        let id = Uuid::new_v4();
        let row = diesel::insert_into(items::table)
            .values((
                items::id.eq(id),
                items::tenant_id.eq(tenant_id),
                items::branch_id.eq(branch_id),
                items::category_id.eq(input.category_id),
                items::name.eq(&input.name),
                items::name_ar.eq(&input.name_ar),
                items::name_fr.eq(&input.name_fr),
                items::price_cents.eq(input.price_cents),
                items::tax_rate_bps.eq(input.tax_rate_bps),
                items::station_id.eq(input.station_id),
                items::available.eq(input.available.unwrap_or(true)),
            ))
            .returning(ITEM_COLUMNS)
            .get_result::<ItemTuple>(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.item_created",
            "item",
            &id.to_string(),
        )
        .await?;
        Ok(item_row(row))
    })
    .await
}

async fn load_item(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<ItemRow, DbError> {
    let row = items::table
        .filter(items::id.eq(id))
        .filter(items::tenant_id.eq(tenant_id))
        .filter(items::branch_id.eq(branch_id))
        .select(ITEM_COLUMNS)
        .first::<ItemTuple>(conn)
        .await
        .optional()?
        .ok_or(DbError::NotFound("item not found".to_owned()))?;
    Ok(item_row(row))
}

pub async fn get_item(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<ItemRow, DbError> {
    load_item(conn, tenant_id, branch_id, id).await
}

pub async fn list_items(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    include_archived: bool,
) -> Result<Vec<ItemRow>, DbError> {
    let mut query = items::table
        .filter(items::tenant_id.eq(tenant_id))
        .filter(items::branch_id.eq(branch_id))
        .filter(items::active.eq(true))
        .into_boxed();
    if !include_archived {
        query = query.filter(items::archived.eq(false));
    }
    let rows = query
        .select(ITEM_COLUMNS)
        .order(items::name.asc())
        .load::<ItemTuple>(conn)
        .await?;
    Ok(rows.into_iter().map(item_row).collect())
}

pub async fn update_item(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
    changes: UpdateItem,
    audit_action: &str,
) -> Result<ItemRow, DbError> {
    let audit_action = audit_action.to_owned();
    conn.transaction(async move |conn| {
        load_item(conn, tenant_id, branch_id, id).await?;
        ensure_reference_exists(conn, tenant_id, branch_id, changes.category_id, None).await?;
        if let Some(station_id) = changes.station_id.as_ref() {
            ensure_reference_exists(conn, tenant_id, branch_id, None, *station_id).await?;
        }
        let mut touch = false;
        if let Some(name) = changes.name.as_ref() {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::name.eq(name))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_ar) = changes.name_ar.clone() {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::name_ar.eq(name_ar))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_fr) = changes.name_fr.clone() {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::name_fr.eq(name_fr))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(category_id) = changes.category_id {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::category_id.eq(category_id))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(price_cents) = changes.price_cents {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::price_cents.eq(price_cents))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(tax_rate_bps) = changes.tax_rate_bps {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::tax_rate_bps.eq(tax_rate_bps))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(station_id) = changes.station_id {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::station_id.eq(station_id))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(available) = changes.available {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::available.eq(available))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if touch {
            diesel::update(items::table.filter(items::id.eq(id)))
                .set(items::updated_at.eq(Utc::now()))
                .execute(&mut *conn)
                .await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            &audit_action,
            "item",
            &id.to_string(),
        )
        .await?;
        load_item(conn, tenant_id, branch_id, id).await
    })
    .await
}

pub async fn archive_item(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
) -> Result<ItemRow, DbError> {
    conn.transaction(async move |conn| {
        load_item(conn, tenant_id, branch_id, id).await?;
        let row = diesel::update(items::table.filter(items::id.eq(id)))
            .set((items::archived.eq(true), items::updated_at.eq(Utc::now())))
            .returning(ITEM_COLUMNS)
            .get_result::<ItemTuple>(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.item_archived",
            "item",
            &id.to_string(),
        )
        .await?;
        Ok(item_row(row))
    })
    .await
}
