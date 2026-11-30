//! Catalog modifier/combo endpoints — P2.2. Modifier groups with nested
//! options, item↔group links and combos with item lines. Reads need
//! `catalog.read`, writes need `catalog.write`; everything is tenant/branch
//! scoped. Input accepts snake_case (Rust M1) and camelCase (TS client).

use actix_web::{Responder, Result, http::StatusCode, web};
use ros_db::DbPool;
use ros_db::repositories::modifiers as repo;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::auth_guard::{CatalogRead, CatalogWrite};
use crate::error::ApiError;
use crate::serde_utils::deserialize_some;

fn parse_uuid(raw: &str, label: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(raw).map_err(|error| ApiError::BadRequest(format!("{label}: {error}")))
}

fn check_name(value: &str) -> Result<(), ApiError> {
    if value.trim().is_empty() || value.chars().count() > 120 {
        return Err(ApiError::BadRequest(
            "name must be 1..=120 non-blank characters".to_owned(),
        ));
    }
    Ok(())
}

fn check_optional_name(value: Option<&str>, label: &str) -> Result<(), ApiError> {
    if let Some(value) = value {
        check_name(value)
            .map_err(|_| ApiError::BadRequest(format!("{label} must be non-blank")))?;
    }
    Ok(())
}

fn check_clearable_name(value: Option<&Option<String>>, label: &str) -> Result<(), ApiError> {
    if let Some(Some(value)) = value {
        check_name(value)
            .map_err(|_| ApiError::BadRequest(format!("{label} must be non-blank")))?;
    }
    Ok(())
}

fn check_tax_rate_bps(value: i32) -> Result<(), ApiError> {
    if !(0..=10_000).contains(&value) {
        return Err(ApiError::BadRequest(
            "tax_rate_bps must be 0..=10000".to_owned(),
        ));
    }
    Ok(())
}

/// Validate selection bounds; `max_select` is `None` (unlimited) or >= 1 and
/// >= `min_select`.
fn check_bounds(min_select: i32, max_select: Option<i32>) -> Result<(), ApiError> {
    if min_select < 0 {
        return Err(ApiError::BadRequest("min_select must be >= 0".to_owned()));
    }
    if let Some(max_select) = max_select {
        if max_select < 1 {
            return Err(ApiError::BadRequest(
                "max_select must be >= 1 when set".to_owned(),
            ));
        }
        if max_select < min_select {
            return Err(ApiError::BadRequest(
                "max_select must be >= min_select".to_owned(),
            ));
        }
    }
    Ok(())
}

// -------------------------------------------------------------------- DTOs

#[derive(Debug, Serialize)]
pub struct ModifierOptionResponse {
    pub id: String,
    pub group_id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_fr: Option<String>,
    pub price_delta_cents: i64,
    pub position: i32,
    pub available: bool,
    pub archived: bool,
}

impl From<repo::ModifierOptionRow> for ModifierOptionResponse {
    fn from(row: repo::ModifierOptionRow) -> Self {
        Self {
            id: row.id.to_string(),
            group_id: row.group_id.to_string(),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            price_delta_cents: row.price_delta_cents,
            position: row.position,
            available: row.available,
            archived: row.archived,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ModifierGroupResponse {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_fr: Option<String>,
    pub min_select: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_select: Option<i32>,
    /// Derived: a group is mandatory when at least one selection is required.
    pub required: bool,
    pub position: i32,
    pub archived: bool,
    pub options: Vec<ModifierOptionResponse>,
}

impl From<repo::ModifierGroupRow> for ModifierGroupResponse {
    fn from(row: repo::ModifierGroupRow) -> Self {
        Self {
            id: row.id.to_string(),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            min_select: row.min_select,
            max_select: row.max_select,
            required: row.min_select >= 1,
            position: row.position,
            archived: row.archived,
            options: row
                .options
                .into_iter()
                .map(ModifierOptionResponse::from)
                .collect(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ComboItemResponse {
    pub item_id: String,
    pub name: String,
    pub price_cents: i64,
    pub quantity: i32,
    pub position: i32,
}

impl From<repo::ComboItemRow> for ComboItemResponse {
    fn from(row: repo::ComboItemRow) -> Self {
        Self {
            item_id: row.item_id.to_string(),
            name: row.name,
            price_cents: row.price_cents,
            quantity: row.quantity,
            position: row.position,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ComboResponse {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_fr: Option<String>,
    pub price_cents: i64,
    pub tax_rate_bps: i32,
    pub available: bool,
    pub archived: bool,
    pub items: Vec<ComboItemResponse>,
}

impl From<repo::ComboRow> for ComboResponse {
    fn from(row: repo::ComboRow) -> Self {
        Self {
            id: row.id.to_string(),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            price_cents: row.price_cents,
            tax_rate_bps: row.tax_rate_bps,
            available: row.available,
            archived: row.archived,
            items: row.items.into_iter().map(ComboItemResponse::from).collect(),
        }
    }
}

// ---------------------------------------------------------------- requests

#[derive(Debug, Deserialize, Validate)]
pub struct ModifierGroupCreateRequest {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[serde(alias = "nameAr")]
    pub name_ar: Option<String>,
    #[serde(alias = "nameFr")]
    pub name_fr: Option<String>,
    #[serde(alias = "minSelect", default)]
    pub min_select: i32,
    #[serde(alias = "maxSelect")]
    pub max_select: Option<i32>,
    pub position: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct ModifierGroupUpdateRequest {
    pub name: Option<String>,
    /// `null` clears the value; a string sets it; absent keeps it.
    #[serde(default, alias = "nameAr", deserialize_with = "deserialize_some")]
    pub name_ar: Option<Option<String>>,
    #[serde(default, alias = "nameFr", deserialize_with = "deserialize_some")]
    pub name_fr: Option<Option<String>>,
    #[serde(alias = "minSelect")]
    pub min_select: Option<i32>,
    /// `null` clears the bound (unlimited selections).
    #[serde(default, alias = "maxSelect", deserialize_with = "deserialize_some")]
    pub max_select: Option<Option<i32>>,
    pub position: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ModifierOptionCreateRequest {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[serde(alias = "nameAr")]
    pub name_ar: Option<String>,
    #[serde(alias = "nameFr")]
    pub name_fr: Option<String>,
    #[serde(alias = "priceDeltaCents", default)]
    pub price_delta_cents: i64,
    pub position: Option<i32>,
    pub available: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ModifierOptionUpdateRequest {
    pub name: Option<String>,
    /// `null` clears the value; a string sets it; absent keeps it.
    #[serde(default, alias = "nameAr", deserialize_with = "deserialize_some")]
    pub name_ar: Option<Option<String>>,
    #[serde(default, alias = "nameFr", deserialize_with = "deserialize_some")]
    pub name_fr: Option<Option<String>>,
    #[serde(alias = "priceDeltaCents")]
    pub price_delta_cents: Option<i64>,
    pub position: Option<i32>,
    pub available: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ItemModifierGroupsRequest {
    #[serde(alias = "groupIds", default)]
    pub group_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ComboItemInput {
    #[serde(alias = "itemId")]
    pub item_id: String,
    pub quantity: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ComboCreateRequest {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[serde(alias = "nameAr")]
    pub name_ar: Option<String>,
    #[serde(alias = "nameFr")]
    pub name_fr: Option<String>,
    #[serde(alias = "priceCents", default)]
    pub price_cents: i64,
    #[serde(alias = "taxRateBps", default)]
    pub tax_rate_bps: i32,
    pub available: Option<bool>,
    #[serde(default)]
    pub items: Vec<ComboItemInput>,
}

#[derive(Debug, Deserialize)]
pub struct ComboUpdateRequest {
    pub name: Option<String>,
    /// `null` clears the value; a string sets it; absent keeps it.
    #[serde(default, alias = "nameAr", deserialize_with = "deserialize_some")]
    pub name_ar: Option<Option<String>>,
    #[serde(default, alias = "nameFr", deserialize_with = "deserialize_some")]
    pub name_fr: Option<Option<String>>,
    #[serde(alias = "priceCents")]
    pub price_cents: Option<i64>,
    #[serde(alias = "taxRateBps")]
    pub tax_rate_bps: Option<i32>,
    pub available: Option<bool>,
    /// Present (even empty) replaces the item set.
    #[serde(default)]
    pub items: Option<Vec<ComboItemInput>>,
}

#[derive(Debug, Deserialize)]
pub struct ArchiveQuery {
    #[serde(alias = "includeArchived")]
    pub include_archived: Option<bool>,
}

/// Validate one combo item set: non-empty, quantities >= 1, no duplicates.
fn check_combo_items(items: &[ComboItemInput]) -> Result<Vec<repo::NewComboItem>, ApiError> {
    if items.is_empty() {
        return Err(ApiError::BadRequest(
            "a combo needs at least one item".to_owned(),
        ));
    }
    let mut parsed = Vec::with_capacity(items.len());
    for line in items {
        let item_id = parse_uuid(&line.item_id, "item id")?;
        let quantity = line.quantity.unwrap_or(1);
        if quantity < 1 {
            return Err(ApiError::BadRequest("quantity must be >= 1".to_owned()));
        }
        if parsed
            .iter()
            .any(|existing: &repo::NewComboItem| existing.item_id == item_id)
        {
            return Err(ApiError::BadRequest("duplicate item in combo".to_owned()));
        }
        parsed.push(repo::NewComboItem { item_id, quantity });
    }
    Ok(parsed)
}

// --------------------------------------------------------- modifier groups

pub async fn create_modifier_group(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    body: web::Json<ModifierGroupCreateRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    check_name(&body.name)?;
    check_optional_name(body.name_ar.as_deref(), "name_ar")?;
    check_optional_name(body.name_fr.as_deref(), "name_fr")?;
    check_bounds(body.min_select, body.max_select)?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::create_modifier_group(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        repo::NewModifierGroup {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            min_select: body.min_select,
            max_select: body.max_select,
            position: body.position.unwrap_or(0),
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ModifierGroupResponse::from(row))
        .customize()
        .with_status(StatusCode::CREATED))
}

pub async fn list_modifier_groups(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    query: web::Query<ArchiveQuery>,
) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::list_modifier_groups(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        query.include_archived.unwrap_or(false),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter()
            .map(ModifierGroupResponse::from)
            .collect::<Vec<_>>(),
    ))
}

pub async fn get_modifier_group(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "modifier group id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::get_modifier_group(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ModifierGroupResponse::from(row)))
}

pub async fn update_modifier_group(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
    body: web::Json<ModifierGroupUpdateRequest>,
) -> Result<impl Responder> {
    check_optional_name(body.name.as_deref(), "name")?;
    check_clearable_name(body.name_ar.as_ref(), "name_ar")?;
    check_clearable_name(body.name_fr.as_ref(), "name_fr")?;
    let id = parse_uuid(&path, "modifier group id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    // Bounds are validated against the merged (current + patch) values so a
    // partial patch cannot silently cross the other bound.
    let current = repo::get_modifier_group(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    let merged_min = body.min_select.unwrap_or(current.min_select);
    let merged_max = match body.max_select {
        Some(explicit) => explicit,
        None => current.max_select,
    };
    check_bounds(merged_min, merged_max)?;
    let row = repo::update_modifier_group(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
        repo::UpdateModifierGroup {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            min_select: body.min_select,
            max_select: body.max_select,
            position: body.position,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ModifierGroupResponse::from(row)))
}

pub async fn archive_modifier_group(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "modifier group id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::archive_modifier_group(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ModifierGroupResponse::from(row)))
}

// -------------------------------------------------------- modifier options

pub async fn create_modifier_option(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
    body: web::Json<ModifierOptionCreateRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    check_name(&body.name)?;
    check_optional_name(body.name_ar.as_deref(), "name_ar")?;
    check_optional_name(body.name_fr.as_deref(), "name_fr")?;
    if body.price_delta_cents < 0 {
        return Err(
            ApiError::BadRequest("price_delta_cents must not be negative".to_owned()).into(),
        );
    }
    let group_id = parse_uuid(&path, "modifier group id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::create_modifier_option(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        group_id,
        repo::NewModifierOption {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            price_delta_cents: body.price_delta_cents,
            position: body.position.unwrap_or(0),
            available: body.available,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ModifierOptionResponse::from(row))
        .customize()
        .with_status(StatusCode::CREATED))
}

pub async fn update_modifier_option(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<(String, String)>,
    body: web::Json<ModifierOptionUpdateRequest>,
) -> Result<impl Responder> {
    check_optional_name(body.name.as_deref(), "name")?;
    check_clearable_name(body.name_ar.as_ref(), "name_ar")?;
    check_clearable_name(body.name_fr.as_ref(), "name_fr")?;
    if body
        .price_delta_cents
        .is_some_and(|price_delta_cents| price_delta_cents < 0)
    {
        return Err(
            ApiError::BadRequest("price_delta_cents must not be negative".to_owned()).into(),
        );
    }
    let (group_raw, option_raw) = path.into_inner();
    let group_id = parse_uuid(&group_raw, "modifier group id")?;
    let option_id = parse_uuid(&option_raw, "modifier option id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::update_modifier_option(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        group_id,
        option_id,
        repo::UpdateModifierOption {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            price_delta_cents: body.price_delta_cents,
            position: body.position,
            available: body.available,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ModifierOptionResponse::from(row)))
}

pub async fn archive_modifier_option(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<(String, String)>,
) -> Result<impl Responder> {
    let (group_raw, option_raw) = path.into_inner();
    let group_id = parse_uuid(&group_raw, "modifier group id")?;
    let option_id = parse_uuid(&option_raw, "modifier option id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::archive_modifier_option(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        group_id,
        option_id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ModifierOptionResponse::from(row)))
}

// ----------------------------------------------------- item ↔ group links

pub async fn get_item_modifier_groups(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let item_id = parse_uuid(&path, "item id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    // Unknown items surface as an empty POS list; scope is enforced by the
    // query filters.
    let rows = repo::list_modifier_groups_for_item(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        item_id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter()
            .map(ModifierGroupResponse::from)
            .collect::<Vec<_>>(),
    ))
}

pub async fn set_item_modifier_groups(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
    body: web::Json<ItemModifierGroupsRequest>,
) -> Result<impl Responder> {
    let item_id = parse_uuid(&path, "item id")?;
    let mut group_ids = Vec::with_capacity(body.group_ids.len());
    for raw in &body.group_ids {
        let group_id = parse_uuid(raw, "group id")?;
        if group_ids.contains(&group_id) {
            return Err(ApiError::BadRequest("duplicate group id in request".to_owned()).into());
        }
        group_ids.push(group_id);
    }
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::set_item_modifier_groups(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        item_id,
        group_ids,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter()
            .map(ModifierGroupResponse::from)
            .collect::<Vec<_>>(),
    ))
}

// ------------------------------------------------------------------ combos

pub async fn create_combo(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    body: web::Json<ComboCreateRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    check_name(&body.name)?;
    check_optional_name(body.name_ar.as_deref(), "name_ar")?;
    check_optional_name(body.name_fr.as_deref(), "name_fr")?;
    if body.price_cents < 0 {
        return Err(ApiError::BadRequest("price_cents must not be negative".to_owned()).into());
    }
    check_tax_rate_bps(body.tax_rate_bps)?;
    let items = check_combo_items(&body.items)?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::create_combo(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        repo::NewCombo {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            price_cents: body.price_cents,
            tax_rate_bps: body.tax_rate_bps,
            available: body.available,
            items,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ComboResponse::from(row))
        .customize()
        .with_status(StatusCode::CREATED))
}

pub async fn list_combos(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    query: web::Query<ArchiveQuery>,
) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::list_combos(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        query.include_archived.unwrap_or(false),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter()
            .map(ComboResponse::from)
            .collect::<Vec<_>>(),
    ))
}

pub async fn get_combo(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "combo id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::get_combo(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ComboResponse::from(row)))
}

pub async fn update_combo(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
    body: web::Json<ComboUpdateRequest>,
) -> Result<impl Responder> {
    check_optional_name(body.name.as_deref(), "name")?;
    check_clearable_name(body.name_ar.as_ref(), "name_ar")?;
    check_clearable_name(body.name_fr.as_ref(), "name_fr")?;
    if body.price_cents.is_some_and(|price_cents| price_cents < 0) {
        return Err(ApiError::BadRequest("price_cents must not be negative".to_owned()).into());
    }
    if let Some(tax_rate_bps) = body.tax_rate_bps {
        check_tax_rate_bps(tax_rate_bps)?;
    }
    let items = match body.items.as_ref() {
        Some(items) => Some(check_combo_items(items)?),
        None => None,
    };
    let id = parse_uuid(&path, "combo id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::update_combo(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
        repo::UpdateCombo {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            price_cents: body.price_cents,
            tax_rate_bps: body.tax_rate_bps,
            available: body.available,
            items,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ComboResponse::from(row)))
}

pub async fn archive_combo(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "combo id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::archive_combo(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ComboResponse::from(row)))
}

/// Modifier/combo resources inside the shared `/catalog` scope. They are
/// merged into `catalog::scope()` via `.configure(...)` — a sibling scope
/// with the same prefix would never be reached, because Actix stops at the
/// first scope whose prefix matches.
pub fn register(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/modifier-groups")
            .route(web::get().to(list_modifier_groups))
            .route(web::post().to(create_modifier_group)),
    )
    .service(
        web::resource("/modifier-groups/{id}")
            .route(web::get().to(get_modifier_group))
            .route(web::patch().to(update_modifier_group))
            .route(web::delete().to(archive_modifier_group)),
    )
    .service(
        web::resource("/modifier-groups/{id}/options")
            .route(web::post().to(create_modifier_option)),
    )
    .service(
        web::resource("/modifier-groups/{id}/options/{option_id}")
            .route(web::patch().to(update_modifier_option))
            .route(web::delete().to(archive_modifier_option)),
    )
    .service(
        web::resource("/items/{id}/modifier-groups")
            .route(web::get().to(get_item_modifier_groups))
            .route(web::put().to(set_item_modifier_groups)),
    )
    .service(
        web::resource("/combos")
            .route(web::get().to(list_combos))
            .route(web::post().to(create_combo)),
    )
    .service(
        web::resource("/combos/{id}")
            .route(web::get().to(get_combo))
            .route(web::patch().to(update_combo))
            .route(web::delete().to(archive_combo)),
    );
}
