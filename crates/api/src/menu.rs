//! POS menu snapshot — categories with their items, grouped for ordering
//! surfaces. Reads need `catalog.read`; everything is tenant/branch scoped.
//! Archived rows are hidden; item availability is preserved so the client can
//! grey out out-of-stock items instead of hiding them.

use std::collections::HashMap;

use actix_web::{Responder, Result, web};
use ros_db::DbPool;
use ros_db::repositories::catalog as repo;
use serde::Serialize;
use uuid::Uuid;

use crate::auth_guard::CatalogRead;
use crate::error::ApiError;

#[derive(Debug, Serialize)]
struct MenuItem {
    id: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name_fr: Option<String>,
    price_cents: i64,
    tax_rate_bps: i32,
    available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    station_id: Option<String>,
}

impl From<repo::ItemRow> for MenuItem {
    fn from(row: repo::ItemRow) -> Self {
        Self {
            id: row.id.to_string(),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            price_cents: row.price_cents,
            tax_rate_bps: row.tax_rate_bps,
            available: row.available,
            station_id: row.station_id.map(|id| id.to_string()),
        }
    }
}

#[derive(Debug, Serialize)]
struct MenuCategory {
    id: String,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    name_ar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name_fr: Option<String>,
    position: i32,
    items: Vec<MenuItem>,
}

impl From<repo::CategoryRow> for MenuCategory {
    fn from(row: repo::CategoryRow) -> Self {
        Self {
            id: row.id.to_string(),
            name: row.name,
            name_ar: row.name_ar,
            name_fr: row.name_fr,
            position: row.position,
            items: Vec::new(),
        }
    }
}

#[derive(Debug, Serialize)]
struct MenuResponse {
    categories: Vec<MenuCategory>,
}

pub async fn get_menu(
    guard: CatalogRead,
    pool: web::Data<DbPool>,
) -> Result<impl Responder, ApiError> {
    let mut connection = pool
        .get()
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    let tenant_id = guard.0.restaurant_id;
    let branch_id = guard.0.branch_id;

    let rows = repo::list_categories(&mut connection, tenant_id, branch_id, false)
        .await
        .map_err(ApiError::from)?;
    let items = repo::list_items(&mut connection, tenant_id, branch_id, false)
        .await
        .map_err(ApiError::from)?;

    let mut items_by_category: HashMap<Uuid, Vec<MenuItem>> = HashMap::new();
    for item in items {
        if let Some(category_id) = item.category_id {
            items_by_category
                .entry(category_id)
                .or_default()
                .push(MenuItem::from(item));
        }
    }

    let categories = rows
        .into_iter()
        .map(|row| {
            let id = row.id;
            let mut category = MenuCategory::from(row);
            if let Some(items) = items_by_category.get_mut(&id) {
                category.items = std::mem::take(items);
            }
            category
        })
        .collect();

    Ok(web::Json(MenuResponse { categories }))
}
