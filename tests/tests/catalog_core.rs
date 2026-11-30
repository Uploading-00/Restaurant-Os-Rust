//! P2.1 — Catalog core: categories/items CRUD, bilingual names, archived,
//! availability, tax_rate_bps and kitchen stations. All on `/api/v1`.

mod common;

use actix_web::{http::StatusCode, test};
use common::{TestDb, TestService, app_for, bootstrap};
use serde_json::{Value, json};

async fn post(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
    body: Value,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::post()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .set_json(&body)
            .to_request(),
    )
    .await
}

async fn patch(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
    body: Value,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::patch()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .set_json(&body)
            .to_request(),
    )
    .await
}

async fn delete(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::delete()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .to_request(),
    )
    .await
}

async fn get(app: &impl TestService, uri: &str, cookie: &str) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::get()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .to_request(),
    )
    .await
}

#[actix_web::test]
async fn category_crud_with_bilingual_names_position_and_archive() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    // CREATE with bilingual names and sort position.
    let created = post(
        &app,
        "/api/v1/catalog/categories",
        &cookie,
        json!({ "name": "المشروبات", "name_ar": "المشروبات", "name_fr": "Boissons", "position": 2 }),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED, "create category");
    let body: Value = test::read_body_json(created).await;
    let id = body["id"].as_str().unwrap().to_owned();
    assert_eq!(body["name_ar"], "المشروبات");
    assert_eq!(body["name_fr"], "Boissons");
    assert_eq!(body["position"], 2);
    assert_eq!(body["archived"], false);

    // READ single.
    let single = get(&app, &format!("/api/v1/catalog/categories/{id}"), &cookie).await;
    assert_eq!(single.status(), StatusCode::OK, "get category");

    // UPDATE partial (French label + position).
    let updated = patch(
        &app,
        &format!("/api/v1/catalog/categories/{id}"),
        &cookie,
        json!({ "name_fr": "Boissons chaudes", "position": 5 }),
    )
    .await;
    assert_eq!(updated.status(), StatusCode::OK, "patch category");
    let updated_body: Value = test::read_body_json(updated).await;
    assert_eq!(updated_body["name_fr"], "Boissons chaudes");
    assert_eq!(updated_body["name_ar"], "المشروبات");

    // Explicit `null` clears an optional field; absent fields are untouched.
    let cleared = patch(
        &app,
        &format!("/api/v1/catalog/categories/{id}"),
        &cookie,
        json!({ "name_ar": null }),
    )
    .await;
    assert_eq!(cleared.status(), StatusCode::OK, "clear name_ar");
    let cleared_body: Value = test::read_body_json(cleared).await;
    assert!(
        cleared_body["name_ar"].is_null(),
        "explicit null must clear name_ar"
    );
    assert_eq!(
        cleared_body["name_fr"], "Boissons chaudes",
        "absent fields stay untouched"
    );

    // ARCHIVE via DELETE (soft delete).
    let archived = delete(&app, &format!("/api/v1/catalog/categories/{id}"), &cookie).await;
    assert_eq!(archived.status(), StatusCode::OK, "archive category");

    // List excludes archived by default.
    let list = get(&app, "/api/v1/catalog/categories", &cookie).await;
    let list_body: Value = test::read_body_json(list).await;
    assert!(
        list_body.as_array().unwrap().iter().all(|c| c["id"] != *id),
        "archived category must be hidden by default"
    );

    // …and can be included explicitly.
    let included = get(
        &app,
        "/api/v1/catalog/categories?include_archived=true",
        &cookie,
    )
    .await;
    let included_body: Value = test::read_body_json(included).await;
    assert!(
        included_body
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["id"] == *id && c["archived"] == true),
        "include_archived=true must show the archived category"
    );

    // Blank name is rejected on create.
    let blank = post(
        &app,
        "/api/v1/catalog/categories",
        &cookie,
        json!({ "name": "   " }),
    )
    .await;
    assert_eq!(blank.status(), StatusCode::BAD_REQUEST, "blank name");
}

#[actix_web::test]
async fn station_crud_and_item_tax_availability() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let category = post(
        &app,
        "/api/v1/catalog/categories",
        &cookie,
        json!({ "name": "Grill" }),
    )
    .await;
    let category: Value = test::read_body_json(category).await;
    let category_id = category["id"].as_str().unwrap().to_owned();

    // Station lifecycle.
    let station = post(
        &app,
        "/api/v1/catalog/stations",
        &cookie,
        json!({ "name": "Grill station", "name_ar": "مشواة", "name_fr": "Grillade" }),
    )
    .await;
    assert_eq!(station.status(), StatusCode::CREATED, "create station");
    let station_body: Value = test::read_body_json(station).await;
    let station_id = station_body["id"].as_str().unwrap().to_owned();
    assert_eq!(station_body["name_ar"], "مشواة");

    // Item creation with camelCase (TS shape) + tax + station + category.
    let item = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({
            "name": "كباب",
            "nameAr": "كباب مشوي",
            "nameFr": "Kebab grillé",
            "categoryId": category_id,
            "priceCents": 4500,
            "taxRateBps": 1000,
            "stationId": station_id
        }),
    )
    .await;
    assert_eq!(item.status(), StatusCode::CREATED, "create full item");
    let item_body: Value = test::read_body_json(item).await;
    let item_id = item_body["id"].as_str().unwrap().to_owned();
    assert_eq!(item_body["price_cents"], 4500);
    assert_eq!(item_body["tax_rate_bps"], 1000);
    assert_eq!(item_body["station_id"], station_id.as_str());
    assert_eq!(item_body["available"], true);
    assert_eq!(item_body["archived"], false);

    // List shows the new fields.
    let list = get(&app, "/api/v1/catalog/items", &cookie).await;
    let list_body: Value = test::read_body_json(list).await;
    let listed = list_body
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == *item_id)
        .expect("item in list");
    assert_eq!(listed["tax_rate_bps"], 1000);
    assert_eq!(listed["station_id"], station_id.as_str());

    // Availability toggle.
    let unavailable = patch(
        &app,
        &format!("/api/v1/catalog/items/{item_id}"),
        &cookie,
        json!({ "available": false }),
    )
    .await;
    assert_eq!(unavailable.status(), StatusCode::OK, "toggle availability");
    let unavailable_body: Value = test::read_body_json(unavailable).await;
    assert_eq!(unavailable_body["available"], false);

    // Archive item via DELETE; single read still returns it.
    let archived = delete(&app, &format!("/api/v1/catalog/items/{item_id}"), &cookie).await;
    assert_eq!(archived.status(), StatusCode::OK, "archive item");
    let list_after = get(&app, "/api/v1/catalog/items", &cookie).await;
    let list_after_body: Value = test::read_body_json(list_after).await;
    assert!(
        list_after_body
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i["id"] != *item_id),
        "archived item hidden from list"
    );
    let single = get(&app, &format!("/api/v1/catalog/items/{item_id}"), &cookie).await;
    assert_eq!(single.status(), StatusCode::OK, "archived item readable");

    // Station archive hides it from the default station list.
    let station_archived = delete(
        &app,
        &format!("/api/v1/catalog/stations/{station_id}"),
        &cookie,
    )
    .await;
    assert_eq!(station_archived.status(), StatusCode::OK, "archive station");
    let stations = get(&app, "/api/v1/catalog/stations", &cookie).await;
    let stations_body: Value = test::read_body_json(stations).await;
    assert!(
        stations_body
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["id"] != station_id),
        "archived station hidden"
    );
}

#[actix_web::test]
async fn duplicate_names_conflict_with_409() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let first = post(
        &app,
        "/api/v1/catalog/categories",
        &cookie,
        json!({ "name": "مشروبات" }),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED, "first category");

    // Same name in the same branch violates the UNIQUE constraint → 409,
    // never a 500.
    let duplicate = post(
        &app,
        "/api/v1/catalog/categories",
        &cookie,
        json!({ "name": "مشروبات" }),
    )
    .await;
    assert_eq!(
        duplicate.status(),
        StatusCode::CONFLICT,
        "duplicate category name"
    );
    let duplicate_body: Value = test::read_body_json(duplicate).await;
    assert!(
        duplicate_body["error"].is_string(),
        "error envelope is the flat Rust shape"
    );

    // Stations enforce the same uniqueness per branch.
    let station = post(
        &app,
        "/api/v1/catalog/stations",
        &cookie,
        json!({ "name": "مشواة" }),
    )
    .await;
    assert_eq!(station.status(), StatusCode::CREATED, "first station");
    let station_duplicate = post(
        &app,
        "/api/v1/catalog/stations",
        &cookie,
        json!({ "name": "مشواة" }),
    )
    .await;
    assert_eq!(
        station_duplicate.status(),
        StatusCode::CONFLICT,
        "duplicate station name"
    );
}

#[actix_web::test]
async fn item_validation_rejects_bad_price_tax_station_and_name() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let negative = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "name": "X", "price_cents": -1 }),
    )
    .await;
    assert_eq!(negative.status(), StatusCode::BAD_REQUEST, "negative price");

    let tax_high = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "name": "X", "price_cents": 100, "taxRateBps": 10001 }),
    )
    .await;
    assert_eq!(tax_high.status(), StatusCode::BAD_REQUEST, "tax > 10000");

    let tax_negative = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "name": "X", "price_cents": 100, "tax_rate_bps": -5 }),
    )
    .await;
    assert_eq!(tax_negative.status(), StatusCode::BAD_REQUEST, "tax < 0");

    let blank = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "name": "", "price_cents": 100 }),
    )
    .await;
    assert_eq!(blank.status(), StatusCode::BAD_REQUEST, "blank item name");

    let unknown_station = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "name": "X", "price_cents": 100, "stationId": "00000000-0000-0000-0000-000000000001" }),
    )
    .await;
    assert_eq!(
        unknown_station.status(),
        StatusCode::NOT_FOUND,
        "unknown station"
    );
}

#[actix_web::test]
async fn cashier_reads_catalog_and_toggles_availability_but_cannot_write() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    // Owner creates an item.
    let item = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "name": "Salade", "price_cents": 2000 }),
    )
    .await;
    let item_value: Value = test::read_body_json(item).await;
    let item_id = item_value["id"].as_str().unwrap().to_owned();

    // Create a cashier (P1.3 API) and start a session.
    let created_user = post(
        &app,
        "/api/v1/users",
        &cookie,
        json!({ "displayName": "Cashier Two", "pin": "2468", "roleKeys": ["cashier"] }),
    )
    .await;
    assert_eq!(created_user.status(), StatusCode::CREATED, "create cashier");
    let cashier_login = post(&app, "/api/v1/auth/pin", "", json!({ "pin": "2468" })).await;
    assert_eq!(cashier_login.status(), StatusCode::OK, "cashier login");
    let cashier_cookie: String = cashier_login
        .headers()
        .get("set-cookie")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .expect("cashier cookie")
        .to_owned();

    // Reads are allowed.
    let read = get(&app, "/api/v1/catalog/items", &cashier_cookie).await;
    assert_eq!(read.status(), StatusCode::OK, "cashier reads catalog");

    // Writes need catalog.write → 403.
    let write = post(
        &app,
        "/api/v1/catalog/items",
        &cashier_cookie,
        json!({ "name": "Hack", "price_cents": 1 }),
    )
    .await;
    assert_eq!(write.status(), StatusCode::FORBIDDEN, "cashier create item");

    let write_patch = patch(
        &app,
        &format!("/api/v1/catalog/items/{item_id}"),
        &cashier_cookie,
        json!({ "price_cents": 999999 }),
    )
    .await;
    assert_eq!(
        write_patch.status(),
        StatusCode::FORBIDDEN,
        "cashier patch price"
    );

    // availability.write alone allows toggling availability.
    let toggle = patch(
        &app,
        &format!("/api/v1/catalog/items/{item_id}"),
        &cashier_cookie,
        json!({ "available": false }),
    )
    .await;
    assert_eq!(
        toggle.status(),
        StatusCode::OK,
        "cashier toggles availability"
    );
    let toggle_body: Value = test::read_body_json(toggle).await;
    assert_eq!(toggle_body["available"], false);
}
