//! Catalog endpoints — categories, stations, items. Reads need `catalog.read`,
//! writes need `catalog.write`; availability-only item patches also accept
//! `availability.write`. Both reads and writes are tenant/branch scoped.

use actix_web::{Responder, Result, Scope, http::StatusCode, web};
use ros_db::DbPool;
use ros_db::repositories::catalog as repo;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::auth_guard::{CatalogItemPatch, CatalogRead, CatalogWrite};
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

#[derive(Debug, Deserialize, Validate)]
pub struct CategoryCreateRequest {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[serde(alias = "nameAr")]
    pub name_ar: Option<String>,
    #[serde(alias = "nameFr")]
    pub name_fr: Option<String>,
    pub position: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CategoryUpdateRequest {
    pub name: Option<String>,
    /// `null` clears the value; a string sets it; absent keeps it.
    #[serde(default, alias = "nameAr", deserialize_with = "deserialize_some")]
    pub name_ar: Option<Option<String>>,
    #[serde(default, alias = "nameFr", deserialize_with = "deserialize_some")]
    pub name_fr: Option<Option<String>>,
    pub position: Option<i32>,
}

#[derive(Debug, Serialize)]
pub struct CategoryResponse {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_fr: Option<String>,
    pub position: i32,
    pub archived: bool,
}

impl From<repo::CategoryRow> for CategoryResponse {
    fn from(row: repo::CategoryRow) -> Self {
        Self {
            id: row.id.to_string(),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            position: row.position,
            archived: row.archived,
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct StationCreateRequest {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[serde(alias = "nameAr")]
    pub name_ar: Option<String>,
    #[serde(alias = "nameFr")]
    pub name_fr: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StationUpdateRequest {
    pub name: Option<String>,
    /// `null` clears the value; a string sets it; absent keeps it.
    #[serde(default, alias = "nameAr", deserialize_with = "deserialize_some")]
    pub name_ar: Option<Option<String>>,
    #[serde(default, alias = "nameFr", deserialize_with = "deserialize_some")]
    pub name_fr: Option<Option<String>>,
}

#[derive(Debug, Serialize)]
pub struct StationResponse {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_fr: Option<String>,
    pub archived: bool,
}

impl From<repo::StationRow> for StationResponse {
    fn from(row: repo::StationRow) -> Self {
        Self {
            id: row.id.to_string(),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            archived: row.archived,
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct ItemCreateRequest {
    #[validate(length(min = 1, max = 120))]
    pub name: String,
    #[serde(alias = "nameAr")]
    pub name_ar: Option<String>,
    #[serde(alias = "nameFr")]
    pub name_fr: Option<String>,
    #[serde(alias = "categoryId")]
    pub category_id: Option<String>,
    #[serde(alias = "priceCents", default)]
    pub price_cents: i64,
    #[serde(alias = "taxRateBps", default)]
    pub tax_rate_bps: i32,
    #[serde(alias = "stationId")]
    pub station_id: Option<String>,
    pub available: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ItemUpdateRequest {
    pub name: Option<String>,
    /// `null` clears the value; a string sets it; absent keeps it.
    #[serde(default, alias = "nameAr", deserialize_with = "deserialize_some")]
    pub name_ar: Option<Option<String>>,
    #[serde(default, alias = "nameFr", deserialize_with = "deserialize_some")]
    pub name_fr: Option<Option<String>>,
    #[serde(alias = "categoryId")]
    pub category_id: Option<String>,
    #[serde(alias = "priceCents")]
    pub price_cents: Option<i64>,
    #[serde(alias = "taxRateBps")]
    pub tax_rate_bps: Option<i32>,
    /// `null` clears the station; a UUID string assigns it.
    #[serde(default, alias = "stationId", deserialize_with = "deserialize_some")]
    pub station_id: Option<Option<String>>,
    #[serde(alias = "available")]
    pub available: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ItemResponse {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_id: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_fr: Option<String>,
    pub price_cents: i64,
    pub tax_rate_bps: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub station_id: Option<String>,
    pub available: bool,
    pub archived: bool,
}

impl From<repo::ItemRow> for ItemResponse {
    fn from(row: repo::ItemRow) -> Self {
        Self {
            id: row.id.to_string(),
            category_id: row.category_id.map(|id| id.to_string()),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            price_cents: row.price_cents,
            tax_rate_bps: row.tax_rate_bps,
            station_id: row.station_id.map(|id| id.to_string()),
            available: row.available,
            archived: row.archived,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ArchiveQuery {
    #[serde(alias = "includeArchived")]
    pub include_archived: Option<bool>,
}

// ---------------------------------------------------------------- categories

pub async fn create_category(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    body: web::Json<CategoryCreateRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    check_name(&body.name)?;
    check_optional_name(body.name_ar.as_deref(), "name_ar")?;
    check_optional_name(body.name_fr.as_deref(), "name_fr")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::create_category(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        repo::NewCategory {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            position: body.position.unwrap_or(0),
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(CategoryResponse::from(row))
        .customize()
        .with_status(StatusCode::CREATED))
}

pub async fn list_categories(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    query: web::Query<ArchiveQuery>,
) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::list_categories(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        query.include_archived.unwrap_or(false),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter()
            .map(CategoryResponse::from)
            .collect::<Vec<_>>(),
    ))
}

pub async fn get_category(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "category id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::get_category(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(CategoryResponse::from(row)))
}

pub async fn update_category(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
    body: web::Json<CategoryUpdateRequest>,
) -> Result<impl Responder> {
    check_optional_name(body.name.as_deref(), "name")?;
    check_clearable_name(body.name_ar.as_ref(), "name_ar")?;
    check_clearable_name(body.name_fr.as_ref(), "name_fr")?;
    let id = parse_uuid(&path, "category id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::update_category(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
        repo::UpdateCategory {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            position: body.position,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(CategoryResponse::from(row)))
}

pub async fn archive_category(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "category id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::archive_category(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(CategoryResponse::from(row)))
}

// ------------------------------------------------------------------ stations

pub async fn create_station(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    body: web::Json<StationCreateRequest>,
) -> Result<impl Responder> {
    body.validate()
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;
    check_name(&body.name)?;
    check_optional_name(body.name_ar.as_deref(), "name_ar")?;
    check_optional_name(body.name_fr.as_deref(), "name_fr")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::create_station(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        repo::NewStation {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(StationResponse::from(row))
        .customize()
        .with_status(StatusCode::CREATED))
}

pub async fn list_stations(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    query: web::Query<ArchiveQuery>,
) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::list_stations(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        query.include_archived.unwrap_or(false),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter()
            .map(StationResponse::from)
            .collect::<Vec<_>>(),
    ))
}

pub async fn update_station(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
    body: web::Json<StationUpdateRequest>,
) -> Result<impl Responder> {
    check_optional_name(body.name.as_deref(), "name")?;
    check_clearable_name(body.name_ar.as_ref(), "name_ar")?;
    check_clearable_name(body.name_fr.as_ref(), "name_fr")?;
    let id = parse_uuid(&path, "station id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::update_station(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
        repo::UpdateStation {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(StationResponse::from(row)))
}

pub async fn archive_station(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "station id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::archive_station(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(StationResponse::from(row)))
}

// --------------------------------------------------------------------- items

pub async fn create_item(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    body: web::Json<ItemCreateRequest>,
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
    let category_id = body
        .category_id
        .as_deref()
        .map(|raw| parse_uuid(raw, "category id"))
        .transpose()?;
    let station_id = body
        .station_id
        .as_deref()
        .map(|raw| parse_uuid(raw, "station id"))
        .transpose()?;

    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::create_item(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        repo::NewItem {
            category_id,
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            price_cents: body.price_cents,
            tax_rate_bps: body.tax_rate_bps,
            station_id,
            available: body.available,
        },
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ItemResponse::from(row))
        .customize()
        .with_status(StatusCode::CREATED))
}

pub async fn list_items(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    query: web::Query<ArchiveQuery>,
) -> Result<impl Responder> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let rows = repo::list_items(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        query.include_archived.unwrap_or(false),
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(
        rows.into_iter().map(ItemResponse::from).collect::<Vec<_>>(),
    ))
}

pub async fn get_item(
    pool: web::Data<DbPool>,
    guard: CatalogRead,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "item id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::get_item(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ItemResponse::from(row)))
}

pub async fn update_item(
    pool: web::Data<DbPool>,
    guard: CatalogItemPatch,
    path: web::Path<String>,
    body: web::Json<ItemUpdateRequest>,
) -> Result<impl Responder> {
    let (context, full_access) = (guard.0.clone(), guard.1);
    let touches_protected = body.name.is_some()
        || body.name_ar.is_some()
        || body.name_fr.is_some()
        || body.category_id.is_some()
        || body.price_cents.is_some()
        || body.tax_rate_bps.is_some()
        || body.station_id.is_some();
    if !full_access && (touches_protected || body.available.is_none()) {
        // availability.write alone may only toggle `available`.
        return Err(ApiError::Forbidden.into());
    }
    check_optional_name(body.name.as_deref(), "name")?;
    check_clearable_name(body.name_ar.as_ref(), "name_ar")?;
    check_clearable_name(body.name_fr.as_ref(), "name_fr")?;
    if body.price_cents.is_some_and(|price_cents| price_cents < 0) {
        return Err(ApiError::BadRequest("price_cents must not be negative".to_owned()).into());
    }
    if let Some(tax_rate_bps) = body.tax_rate_bps {
        check_tax_rate_bps(tax_rate_bps)?;
    }
    let id = parse_uuid(&path, "item id")?;
    let category_id = body
        .category_id
        .as_deref()
        .map(|raw| parse_uuid(raw, "category id"))
        .transpose()?;
    let station_id = match &body.station_id {
        None => None,
        Some(None) => Some(None),
        Some(Some(raw)) => Some(Some(parse_uuid(raw, "station id")?)),
    };

    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let audit_action = if full_access {
        "catalog.item_updated"
    } else {
        "catalog.item_availability_set"
    };
    let row = repo::update_item(
        &mut connection,
        context.restaurant_id,
        context.branch_id,
        context.user_id,
        id,
        repo::UpdateItem {
            name: body.name.clone(),
            name_ar: body.name_ar.clone(),
            name_fr: body.name_fr.clone(),
            category_id,
            price_cents: body.price_cents,
            tax_rate_bps: body.tax_rate_bps,
            station_id,
            available: body.available,
        },
        audit_action,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ItemResponse::from(row)))
}

pub async fn archive_item(
    pool: web::Data<DbPool>,
    guard: CatalogWrite,
    path: web::Path<String>,
) -> Result<impl Responder> {
    let id = parse_uuid(&path, "item id")?;
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let row = repo::archive_item(
        &mut connection,
        guard.0.restaurant_id,
        guard.0.branch_id,
        guard.0.user_id,
        id,
    )
    .await
    .map_err(ApiError::from)?;
    Ok(web::Json(ItemResponse::from(row)))
}

/// `/catalog/...` routes shared by the root and `/api/v1` scopes.
pub fn scope() -> Scope {
    web::scope("/catalog")
        .service(
            web::resource("/categories")
                .route(web::get().to(list_categories))
                .route(web::post().to(create_category)),
        )
        .service(
            web::resource("/categories/{id}")
                .route(web::get().to(get_category))
                .route(web::patch().to(update_category))
                .route(web::delete().to(archive_category)),
        )
        .service(
            web::resource("/stations")
                .route(web::get().to(list_stations))
                .route(web::post().to(create_station)),
        )
        .service(
            web::resource("/stations/{id}")
                .route(web::patch().to(update_station))
                .route(web::delete().to(archive_station)),
        )
        .service(
            web::resource("/items")
                .route(web::get().to(list_items))
                .route(web::post().to(create_item)),
        )
        .service(
            web::resource("/items/{id}")
                .route(web::get().to(get_item))
                .route(web::patch().to(update_item))
                .route(web::delete().to(archive_item)),
        )
        // P2.2 modifier/combo resources live in the same scope so requests
        // do not stop at this scope's 404 before reaching them.
        .configure(crate::catalog_modifiers::register)
}
