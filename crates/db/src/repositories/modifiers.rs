//! Modifier groups/options, item links and combos (P2.2). Every query is
//! scoped by tenant and branch; every write appends an audit row inside the
//! same transaction, mirroring the P2.1 catalog conventions.

use std::collections::HashMap;

use chrono::Utc;
use diesel::ExpressionMethods;
use diesel::OptionalExtension;
use diesel::QueryDsl;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use uuid::Uuid;

use crate::DbError;
use crate::schema::{
    combo_items, combos, item_modifier_groups, items, modifier_groups, modifier_options,
};

pub struct ModifierGroupRow {
    pub id: Uuid,
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub min_select: i32,
    pub max_select: Option<i32>,
    pub position: i32,
    pub archived: bool,
    pub options: Vec<ModifierOptionRow>,
}

#[derive(Clone)]
pub struct ModifierOptionRow {
    pub id: Uuid,
    pub group_id: Uuid,
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub price_delta_cents: i64,
    pub position: i32,
    pub available: bool,
    pub archived: bool,
}

pub struct NewModifierGroup {
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub min_select: i32,
    pub max_select: Option<i32>,
    pub position: i32,
}

pub struct UpdateModifierGroup {
    pub name: Option<String>,
    /// `Some(None)` clears the value; `Some(Some(x))` sets it.
    pub name_ar: Option<Option<String>>,
    pub name_fr: Option<Option<String>>,
    pub min_select: Option<i32>,
    /// `Some(None)` clears the bound (unlimited); `Some(Some(x))` sets it.
    pub max_select: Option<Option<i32>>,
    pub position: Option<i32>,
}

pub struct NewModifierOption {
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub price_delta_cents: i64,
    pub position: i32,
    /// `None`/`Some(true)` → available; `Some(false)` → hidden from POS.
    pub available: Option<bool>,
}

pub struct UpdateModifierOption {
    pub name: Option<String>,
    pub name_ar: Option<Option<String>>,
    pub name_fr: Option<Option<String>>,
    pub price_delta_cents: Option<i64>,
    pub position: Option<i32>,
    pub available: Option<bool>,
}

#[derive(Clone)]
pub struct ComboItemRow {
    pub item_id: Uuid,
    pub name: String,
    pub price_cents: i64,
    pub quantity: i32,
    pub position: i32,
}

pub struct ComboRow {
    pub id: Uuid,
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub price_cents: i64,
    pub tax_rate_bps: i32,
    pub available: bool,
    pub archived: bool,
    pub items: Vec<ComboItemRow>,
}

pub struct NewComboItem {
    pub item_id: Uuid,
    pub quantity: i32,
}

pub struct NewCombo {
    pub name: String,
    pub name_ar: Option<String>,
    pub name_fr: Option<String>,
    pub price_cents: i64,
    pub tax_rate_bps: i32,
    /// `None`/`Some(true)` → available; `Some(false)` → hidden from POS.
    pub available: Option<bool>,
    pub items: Vec<NewComboItem>,
}

pub struct UpdateCombo {
    pub name: Option<String>,
    /// `Some(None)` clears the value; `Some(Some(x))` sets it.
    pub name_ar: Option<Option<String>>,
    pub name_fr: Option<Option<String>>,
    pub price_cents: Option<i64>,
    pub tax_rate_bps: Option<i32>,
    pub available: Option<bool>,
    /// `Some(lines)` replaces the item set; `None` keeps it.
    pub items: Option<Vec<NewComboItem>>,
}

const GROUP_COLUMNS: (
    modifier_groups::id,
    modifier_groups::name,
    modifier_groups::name_ar,
    modifier_groups::name_fr,
    modifier_groups::min_select,
    modifier_groups::max_select,
    modifier_groups::position,
    modifier_groups::archived,
) = (
    modifier_groups::id,
    modifier_groups::name,
    modifier_groups::name_ar,
    modifier_groups::name_fr,
    modifier_groups::min_select,
    modifier_groups::max_select,
    modifier_groups::position,
    modifier_groups::archived,
);

type GroupTuple = (
    Uuid,
    String,
    Option<String>,
    Option<String>,
    i32,
    Option<i32>,
    i32,
    bool,
);

const OPTION_COLUMNS: (
    modifier_options::id,
    modifier_options::group_id,
    modifier_options::name,
    modifier_options::name_ar,
    modifier_options::name_fr,
    modifier_options::price_delta_cents,
    modifier_options::position,
    modifier_options::available,
    modifier_options::archived,
) = (
    modifier_options::id,
    modifier_options::group_id,
    modifier_options::name,
    modifier_options::name_ar,
    modifier_options::name_fr,
    modifier_options::price_delta_cents,
    modifier_options::position,
    modifier_options::available,
    modifier_options::archived,
);

type OptionTuple = (
    Uuid,
    Uuid,
    String,
    Option<String>,
    Option<String>,
    i64,
    i32,
    bool,
    bool,
);

fn option_row(
    (
        id,
        group_id,
        name,
        name_ar,
        name_fr,
        price_delta_cents,
        position,
        available,
        archived,
    ): OptionTuple,
) -> ModifierOptionRow {
    ModifierOptionRow {
        id,
        group_id,
        name,
        name_ar,
        name_fr,
        price_delta_cents,
        position,
        available,
        archived,
    }
}

async fn load_options_for_groups(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    group_ids: &[Uuid],
    only_active: bool,
) -> Result<HashMap<Uuid, Vec<ModifierOptionRow>>, DbError> {
    let mut options = HashMap::new();
    if group_ids.is_empty() {
        return Ok(options);
    }
    let mut query = modifier_options::table
        .filter(modifier_options::tenant_id.eq(tenant_id))
        .filter(modifier_options::branch_id.eq(branch_id))
        .filter(modifier_options::group_id.eq_any(group_ids))
        .into_boxed();
    if only_active {
        query = query.filter(modifier_options::archived.eq(false));
    }
    let rows = query
        .select(OPTION_COLUMNS)
        .order((
            modifier_options::position.asc(),
            modifier_options::name.asc(),
        ))
        .load::<OptionTuple>(conn)
        .await?;
    for row in rows {
        options
            .entry(row.1)
            .or_insert_with(Vec::new)
            .push(option_row(row));
    }
    Ok(options)
}

async fn group_from_tuple(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    tuple: GroupTuple,
    only_active_options: bool,
) -> Result<ModifierGroupRow, DbError> {
    let (id, name, name_ar, name_fr, min_select, max_select, position, archived) = tuple;
    let mut options = load_options_for_groups(
        conn,
        tenant_id,
        branch_id,
        std::slice::from_ref(&id),
        only_active_options,
    )
    .await?;
    Ok(ModifierGroupRow {
        id,
        name,
        name_ar,
        name_fr,
        min_select,
        max_select,
        position,
        archived,
        options: options.remove(&id).unwrap_or_default(),
    })
}

async fn load_group(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
    only_active_options: bool,
) -> Result<ModifierGroupRow, DbError> {
    let tuple = modifier_groups::table
        .filter(modifier_groups::id.eq(id))
        .filter(modifier_groups::tenant_id.eq(tenant_id))
        .filter(modifier_groups::branch_id.eq(branch_id))
        .select(GROUP_COLUMNS)
        .first::<GroupTuple>(conn)
        .await
        .optional()?
        .ok_or(DbError::NotFound("modifier group not found".to_owned()))?;
    group_from_tuple(conn, tenant_id, branch_id, tuple, only_active_options).await
}

/// Verify an item exists in this tenant/branch; return `NotFound` otherwise.
async fn ensure_item_in_scope(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    item_id: Uuid,
) -> Result<(), DbError> {
    let exists = items::table
        .filter(items::id.eq(item_id))
        .filter(items::tenant_id.eq(tenant_id))
        .filter(items::branch_id.eq(branch_id))
        .select(items::id)
        .first::<Uuid>(conn)
        .await
        .optional()?;
    if exists.is_none() {
        return Err(DbError::NotFound("item not found".to_owned()));
    }
    Ok(())
}

/// Verify a modifier group exists in this tenant/branch.
async fn ensure_group_in_scope(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    group_id: Uuid,
) -> Result<(), DbError> {
    let exists = modifier_groups::table
        .filter(modifier_groups::id.eq(group_id))
        .filter(modifier_groups::tenant_id.eq(tenant_id))
        .filter(modifier_groups::branch_id.eq(branch_id))
        .select(modifier_groups::id)
        .first::<Uuid>(conn)
        .await
        .optional()?;
    if exists.is_none() {
        return Err(DbError::NotFound("modifier group not found".to_owned()));
    }
    Ok(())
}

// ------------------------------------------------------------ modifier groups

pub async fn create_modifier_group(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    input: NewModifierGroup,
) -> Result<ModifierGroupRow, DbError> {
    conn.transaction(async move |conn| {
        let id = Uuid::new_v4();
        let tuple = diesel::insert_into(modifier_groups::table)
            .values((
                modifier_groups::id.eq(id),
                modifier_groups::tenant_id.eq(tenant_id),
                modifier_groups::branch_id.eq(branch_id),
                modifier_groups::name.eq(&input.name),
                modifier_groups::name_ar.eq(&input.name_ar),
                modifier_groups::name_fr.eq(&input.name_fr),
                modifier_groups::min_select.eq(input.min_select),
                modifier_groups::max_select.eq(input.max_select),
                modifier_groups::position.eq(input.position),
            ))
            .returning(GROUP_COLUMNS)
            .get_result::<GroupTuple>(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.modifier_group_created",
            "modifier_group",
            &id.to_string(),
        )
        .await?;
        group_from_tuple(conn, tenant_id, branch_id, tuple, false).await
    })
    .await
}

pub async fn get_modifier_group(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<ModifierGroupRow, DbError> {
    load_group(conn, tenant_id, branch_id, id, false).await
}

pub async fn list_modifier_groups(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    include_archived: bool,
) -> Result<Vec<ModifierGroupRow>, DbError> {
    let mut query = modifier_groups::table
        .filter(modifier_groups::tenant_id.eq(tenant_id))
        .filter(modifier_groups::branch_id.eq(branch_id))
        .into_boxed();
    if !include_archived {
        query = query.filter(modifier_groups::archived.eq(false));
    }
    let tuples = query
        .select(GROUP_COLUMNS)
        .order((modifier_groups::position.asc(), modifier_groups::name.asc()))
        .load::<GroupTuple>(conn)
        .await?;
    let ids: Vec<Uuid> = tuples.iter().map(|tuple| tuple.0).collect();
    let options = load_options_for_groups(conn, tenant_id, branch_id, &ids, false).await?;
    Ok(tuples
        .into_iter()
        .map(
            |(id, name, name_ar, name_fr, min_select, max_select, position, archived)| {
                ModifierGroupRow {
                    id,
                    name,
                    name_ar,
                    name_fr,
                    min_select,
                    max_select,
                    position,
                    archived,
                    options: options.get(&id).cloned().unwrap_or_default(),
                }
            },
        )
        .collect())
}

pub async fn update_modifier_group(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
    changes: UpdateModifierGroup,
) -> Result<ModifierGroupRow, DbError> {
    conn.transaction(async move |conn| {
        load_group(conn, tenant_id, branch_id, id, false).await?;
        let mut touch = false;
        if let Some(name) = changes.name.as_ref() {
            diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
                .set(modifier_groups::name.eq(name))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_ar) = changes.name_ar.clone() {
            diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
                .set(modifier_groups::name_ar.eq(name_ar))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_fr) = changes.name_fr.clone() {
            diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
                .set(modifier_groups::name_fr.eq(name_fr))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(min_select) = changes.min_select {
            diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
                .set(modifier_groups::min_select.eq(min_select))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(max_select) = changes.max_select {
            diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
                .set(modifier_groups::max_select.eq(max_select))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(position) = changes.position {
            diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
                .set(modifier_groups::position.eq(position))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if touch {
            diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
                .set(modifier_groups::updated_at.eq(Utc::now()))
                .execute(&mut *conn)
                .await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.modifier_group_updated",
            "modifier_group",
            &id.to_string(),
        )
        .await?;
        load_group(conn, tenant_id, branch_id, id, false).await
    })
    .await
}

pub async fn archive_modifier_group(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
) -> Result<ModifierGroupRow, DbError> {
    conn.transaction(async move |conn| {
        load_group(conn, tenant_id, branch_id, id, false).await?;
        diesel::update(modifier_groups::table.filter(modifier_groups::id.eq(id)))
            .set((
                modifier_groups::archived.eq(true),
                modifier_groups::updated_at.eq(Utc::now()),
            ))
            .execute(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.modifier_group_archived",
            "modifier_group",
            &id.to_string(),
        )
        .await?;
        load_group(conn, tenant_id, branch_id, id, false).await
    })
    .await
}

// ----------------------------------------------------------- modifier options

pub async fn create_modifier_option(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    group_id: Uuid,
    input: NewModifierOption,
) -> Result<ModifierOptionRow, DbError> {
    conn.transaction(async move |conn| {
        ensure_group_in_scope(conn, tenant_id, branch_id, group_id).await?;
        let id = Uuid::new_v4();
        let row = diesel::insert_into(modifier_options::table)
            .values((
                modifier_options::id.eq(id),
                modifier_options::tenant_id.eq(tenant_id),
                modifier_options::branch_id.eq(branch_id),
                modifier_options::group_id.eq(group_id),
                modifier_options::name.eq(&input.name),
                modifier_options::name_ar.eq(&input.name_ar),
                modifier_options::name_fr.eq(&input.name_fr),
                modifier_options::price_delta_cents.eq(input.price_delta_cents),
                modifier_options::position.eq(input.position),
                modifier_options::available.eq(input.available.unwrap_or(true)),
            ))
            .returning(OPTION_COLUMNS)
            .get_result::<OptionTuple>(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.modifier_option_created",
            "modifier_option",
            &id.to_string(),
        )
        .await?;
        Ok(option_row(row))
    })
    .await
}

async fn load_option(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    group_id: Uuid,
    id: Uuid,
) -> Result<ModifierOptionRow, DbError> {
    let row = modifier_options::table
        .filter(modifier_options::id.eq(id))
        .filter(modifier_options::group_id.eq(group_id))
        .filter(modifier_options::tenant_id.eq(tenant_id))
        .filter(modifier_options::branch_id.eq(branch_id))
        .select(OPTION_COLUMNS)
        .first::<OptionTuple>(conn)
        .await
        .optional()?
        .ok_or(DbError::NotFound("modifier option not found".to_owned()))?;
    Ok(option_row(row))
}

pub async fn get_modifier_option(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    group_id: Uuid,
    id: Uuid,
) -> Result<ModifierOptionRow, DbError> {
    load_option(conn, tenant_id, branch_id, group_id, id).await
}

pub async fn update_modifier_option(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    group_id: Uuid,
    id: Uuid,
    changes: UpdateModifierOption,
) -> Result<ModifierOptionRow, DbError> {
    conn.transaction(async move |conn| {
        load_option(conn, tenant_id, branch_id, group_id, id).await?;
        let mut touch = false;
        if let Some(name) = changes.name.as_ref() {
            diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
                .set(modifier_options::name.eq(name))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_ar) = changes.name_ar.clone() {
            diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
                .set(modifier_options::name_ar.eq(name_ar))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_fr) = changes.name_fr.clone() {
            diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
                .set(modifier_options::name_fr.eq(name_fr))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(price_delta_cents) = changes.price_delta_cents {
            diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
                .set(modifier_options::price_delta_cents.eq(price_delta_cents))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(position) = changes.position {
            diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
                .set(modifier_options::position.eq(position))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(available) = changes.available {
            diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
                .set(modifier_options::available.eq(available))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if touch {
            diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
                .set(modifier_options::updated_at.eq(Utc::now()))
                .execute(&mut *conn)
                .await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.modifier_option_updated",
            "modifier_option",
            &id.to_string(),
        )
        .await?;
        load_option(conn, tenant_id, branch_id, group_id, id).await
    })
    .await
}

pub async fn archive_modifier_option(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    group_id: Uuid,
    id: Uuid,
) -> Result<ModifierOptionRow, DbError> {
    conn.transaction(async move |conn| {
        load_option(conn, tenant_id, branch_id, group_id, id).await?;
        let row = diesel::update(modifier_options::table.filter(modifier_options::id.eq(id)))
            .set((
                modifier_options::archived.eq(true),
                modifier_options::updated_at.eq(Utc::now()),
            ))
            .returning(OPTION_COLUMNS)
            .get_result::<OptionTuple>(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.modifier_option_archived",
            "modifier_option",
            &id.to_string(),
        )
        .await?;
        Ok(option_row(row))
    })
    .await
}

// ------------------------------------------------- item ↔ modifier-group links

/// Replace the modifier groups offered by an item. `group_ids` array order
/// becomes the display position (0, 1, 2, …).
pub async fn set_item_modifier_groups(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    item_id: Uuid,
    group_ids: Vec<Uuid>,
) -> Result<Vec<ModifierGroupRow>, DbError> {
    conn.transaction(async move |conn| {
        ensure_item_in_scope(conn, tenant_id, branch_id, item_id).await?;
        for group_id in &group_ids {
            ensure_group_in_scope(conn, tenant_id, branch_id, *group_id).await?;
        }
        diesel::delete(
            item_modifier_groups::table.filter(item_modifier_groups::item_id.eq(item_id)),
        )
        .execute(&mut *conn)
        .await?;
        let positions: Vec<_> = group_ids
            .iter()
            .enumerate()
            .map(|(position, group_id)| {
                (
                    item_modifier_groups::item_id.eq(item_id),
                    item_modifier_groups::group_id.eq(group_id),
                    item_modifier_groups::position.eq(position as i32),
                )
            })
            .collect();
        if !positions.is_empty() {
            diesel::insert_into(item_modifier_groups::table)
                .values(&positions)
                .execute(&mut *conn)
                .await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.item_modifier_groups_set",
            "item",
            &item_id.to_string(),
        )
        .await?;
        list_modifier_groups_for_item(conn, tenant_id, branch_id, item_id).await
    })
    .await
}

/// POS read model: only non-archived groups with non-archived options,
/// ordered by the link position.
pub async fn list_modifier_groups_for_item(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    item_id: Uuid,
) -> Result<Vec<ModifierGroupRow>, DbError> {
    let tuples = item_modifier_groups::table
        .inner_join(modifier_groups::table)
        .filter(item_modifier_groups::item_id.eq(item_id))
        .filter(modifier_groups::tenant_id.eq(tenant_id))
        .filter(modifier_groups::branch_id.eq(branch_id))
        .filter(modifier_groups::archived.eq(false))
        .order(item_modifier_groups::position.asc())
        .select(GROUP_COLUMNS)
        .load::<GroupTuple>(conn)
        .await?;
    let ids: Vec<Uuid> = tuples.iter().map(|tuple| tuple.0).collect();
    let mut options = load_options_for_groups(conn, tenant_id, branch_id, &ids, true).await?;
    // POS read model: unavailable options are not offered either.
    for group_options in options.values_mut() {
        group_options.retain(|option| option.available);
    }
    Ok(tuples
        .into_iter()
        .map(
            |(id, name, name_ar, name_fr, min_select, max_select, position, archived)| {
                ModifierGroupRow {
                    id,
                    name,
                    name_ar,
                    name_fr,
                    min_select,
                    max_select,
                    position,
                    archived,
                    options: options.remove(&id).unwrap_or_default(),
                }
            },
        )
        .collect())
}

// --------------------------------------------------------------------- combos

async fn load_combo_lines(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    combo_id: Uuid,
) -> Result<Vec<ComboItemRow>, DbError> {
    let rows: Vec<(Uuid, String, i64, i32, i32)> = combo_items::table
        .inner_join(items::table)
        .filter(combo_items::combo_id.eq(combo_id))
        .filter(items::tenant_id.eq(tenant_id))
        .filter(items::branch_id.eq(branch_id))
        .order((combo_items::position.asc(), items::name.asc()))
        .select((
            combo_items::item_id,
            items::name,
            items::price_cents,
            combo_items::quantity,
            combo_items::position,
        ))
        .load(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(
            |(item_id, name, price_cents, quantity, position)| ComboItemRow {
                item_id,
                name,
                price_cents,
                quantity,
                position,
            },
        )
        .collect())
}

async fn combo_from_parts(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    tuple: ComboTuple,
) -> Result<ComboRow, DbError> {
    let (id, name, name_ar, name_fr, price_cents, tax_rate_bps, available, archived) = tuple;
    let items = load_combo_lines(conn, tenant_id, branch_id, id).await?;
    Ok(ComboRow {
        id,
        name,
        name_ar,
        name_fr,
        price_cents,
        tax_rate_bps,
        available,
        archived,
        items,
    })
}

const COMBO_COLUMNS: (
    combos::id,
    combos::name,
    combos::name_ar,
    combos::name_fr,
    combos::price_cents,
    combos::tax_rate_bps,
    combos::available,
    combos::archived,
) = (
    combos::id,
    combos::name,
    combos::name_ar,
    combos::name_fr,
    combos::price_cents,
    combos::tax_rate_bps,
    combos::available,
    combos::archived,
);

type ComboTuple = (
    Uuid,
    String,
    Option<String>,
    Option<String>,
    i64,
    i32,
    bool,
    bool,
);

async fn load_combo(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<ComboRow, DbError> {
    let tuple = combos::table
        .filter(combos::id.eq(id))
        .filter(combos::tenant_id.eq(tenant_id))
        .filter(combos::branch_id.eq(branch_id))
        .select(COMBO_COLUMNS)
        .first::<ComboTuple>(conn)
        .await
        .optional()?
        .ok_or(DbError::NotFound("combo not found".to_owned()))?;
    combo_from_parts(conn, tenant_id, branch_id, tuple).await
}

async fn insert_combo_lines(
    conn: &mut AsyncPgConnection,
    combo_id: Uuid,
    items: &[NewComboItem],
) -> Result<(), DbError> {
    let positions: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(position, line)| {
            (
                combo_items::combo_id.eq(combo_id),
                combo_items::item_id.eq(line.item_id),
                combo_items::quantity.eq(line.quantity),
                combo_items::position.eq(position as i32),
            )
        })
        .collect();
    if !positions.is_empty() {
        diesel::insert_into(combo_items::table)
            .values(&positions)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

pub async fn create_combo(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    input: NewCombo,
) -> Result<ComboRow, DbError> {
    conn.transaction(async move |conn| {
        for line in &input.items {
            ensure_item_in_scope(conn, tenant_id, branch_id, line.item_id).await?;
        }
        let id = Uuid::new_v4();
        let tuple = diesel::insert_into(combos::table)
            .values((
                combos::id.eq(id),
                combos::tenant_id.eq(tenant_id),
                combos::branch_id.eq(branch_id),
                combos::name.eq(&input.name),
                combos::name_ar.eq(&input.name_ar),
                combos::name_fr.eq(&input.name_fr),
                combos::price_cents.eq(input.price_cents),
                combos::tax_rate_bps.eq(input.tax_rate_bps),
                combos::available.eq(input.available.unwrap_or(true)),
            ))
            .returning(COMBO_COLUMNS)
            .get_result::<ComboTuple>(&mut *conn)
            .await?;
        insert_combo_lines(&mut *conn, id, &input.items).await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.combo_created",
            "combo",
            &id.to_string(),
        )
        .await?;
        combo_from_parts(conn, tenant_id, branch_id, tuple).await
    })
    .await
}

pub async fn get_combo(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    id: Uuid,
) -> Result<ComboRow, DbError> {
    load_combo(conn, tenant_id, branch_id, id).await
}

pub async fn list_combos(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    include_archived: bool,
) -> Result<Vec<ComboRow>, DbError> {
    let mut query = combos::table
        .filter(combos::tenant_id.eq(tenant_id))
        .filter(combos::branch_id.eq(branch_id))
        .into_boxed();
    if !include_archived {
        query = query.filter(combos::archived.eq(false));
    }
    let tuples = query
        .select(COMBO_COLUMNS)
        .order(combos::name.asc())
        .load::<ComboTuple>(conn)
        .await?;
    let mut result = Vec::with_capacity(tuples.len());
    for tuple in tuples {
        result.push(combo_from_parts(conn, tenant_id, branch_id, tuple).await?);
    }
    Ok(result)
}

pub async fn update_combo(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
    changes: UpdateCombo,
) -> Result<ComboRow, DbError> {
    conn.transaction(async move |conn| {
        load_combo(conn, tenant_id, branch_id, id).await?;
        if let Some(lines) = changes.items.as_ref() {
            for line in lines {
                ensure_item_in_scope(conn, tenant_id, branch_id, line.item_id).await?;
            }
        }
        let mut touch = false;
        if let Some(name) = changes.name.as_ref() {
            diesel::update(combos::table.filter(combos::id.eq(id)))
                .set(combos::name.eq(name))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_ar) = changes.name_ar.clone() {
            diesel::update(combos::table.filter(combos::id.eq(id)))
                .set(combos::name_ar.eq(name_ar))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(name_fr) = changes.name_fr.clone() {
            diesel::update(combos::table.filter(combos::id.eq(id)))
                .set(combos::name_fr.eq(name_fr))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(price_cents) = changes.price_cents {
            diesel::update(combos::table.filter(combos::id.eq(id)))
                .set(combos::price_cents.eq(price_cents))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(tax_rate_bps) = changes.tax_rate_bps {
            diesel::update(combos::table.filter(combos::id.eq(id)))
                .set(combos::tax_rate_bps.eq(tax_rate_bps))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if let Some(available) = changes.available {
            diesel::update(combos::table.filter(combos::id.eq(id)))
                .set(combos::available.eq(available))
                .execute(&mut *conn)
                .await?;
            touch = true;
        }
        if touch {
            diesel::update(combos::table.filter(combos::id.eq(id)))
                .set(combos::updated_at.eq(Utc::now()))
                .execute(&mut *conn)
                .await?;
        }
        if let Some(lines) = changes.items {
            diesel::delete(combo_items::table.filter(combo_items::combo_id.eq(id)))
                .execute(&mut *conn)
                .await?;
            insert_combo_lines(&mut *conn, id, &lines).await?;
        }
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.combo_updated",
            "combo",
            &id.to_string(),
        )
        .await?;
        load_combo(conn, tenant_id, branch_id, id).await
    })
    .await
}

pub async fn archive_combo(
    conn: &mut AsyncPgConnection,
    tenant_id: Uuid,
    branch_id: Uuid,
    actor_id: Uuid,
    id: Uuid,
) -> Result<ComboRow, DbError> {
    conn.transaction(async move |conn| {
        load_combo(conn, tenant_id, branch_id, id).await?;
        diesel::update(combos::table.filter(combos::id.eq(id)))
            .set((combos::archived.eq(true), combos::updated_at.eq(Utc::now())))
            .execute(&mut *conn)
            .await?;
        super::insert_audit(
            &mut *conn,
            tenant_id,
            branch_id,
            Some(actor_id),
            "catalog.combo_archived",
            "combo",
            &id.to_string(),
        )
        .await?;
        load_combo(conn, tenant_id, branch_id, id).await
    })
    .await
}
