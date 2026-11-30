//! P2.3 — Menu + Uploads: the POS menu snapshot (`GET /menu`) and image
//! uploads (`POST /uploads`, `GET /uploads/{file}` — WebP, ≤ 2 MiB).
//! All on `/api/v1`.

mod common;

use std::sync::Once;

use actix_web::{http::StatusCode, test};
use common::{TestDb, TestService, app_for, bootstrap};
use serde_json::{Value, json};

const MAX_UPLOAD_BYTES: usize = 2 * 1024 * 1024;
const BOUNDARY: &str = "ros-test-boundary";

static UPLOAD_DIR_INIT: Once = Once::new();

fn upload_dir() -> String {
    UPLOAD_DIR_INIT.call_once(|| {
        let dir = std::env::temp_dir().join(format!("ros-uploads-{}", uuid::Uuid::new_v4()));
        // SAFETY: every test in this binary sets the same variable before any
        // handler reads it; the value is identical across threads.
        unsafe { std::env::set_var("ROS_UPLOAD_DIR", &dir) };
    });
    std::env::var("ROS_UPLOAD_DIR").expect("ROS_UPLOAD_DIR set by call_once")
}

/// Minimal WebP: RIFF/WEBP magic with an empty VP8X chunk payload.
fn webp_bytes() -> Vec<u8> {
    let mut bytes = b"RIFF".to_vec();
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(b"WEBP");
    bytes.extend_from_slice(b"VP8X");
    bytes.extend_from_slice(&4u32.to_le_bytes());
    bytes.extend_from_slice(&[0; 4]);
    bytes
}

fn multipart_body(field: &str, filename: &str, content_type: &str, bytes: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{field}\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    body
}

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

async fn post_multipart(
    app: &impl TestService,
    uri: &str,
    cookie: &str,
    body: Vec<u8>,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::post()
            .uri(uri)
            .insert_header(("cookie", cookie))
            .insert_header((
                "content-type",
                format!("multipart/form-data; boundary={BOUNDARY}").as_str(),
            ))
            .set_payload(body)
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
async fn menu_groups_available_items_under_categories_by_position() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    // Empty menu first.
    let empty = get(&app, "/api/v1/menu", &cookie).await;
    assert_eq!(empty.status(), StatusCode::OK);
    let body: Value = test::read_body_json(empty).await;
    assert_eq!(body["categories"], json!([]));

    // Two categories, deliberately created out of position order.
    let drinks = post(
        &app,
        "/api/v1/catalog/categories",
        &cookie,
        json!({ "name": "Drinks", "nameAr": "مشروبات", "position": 2 }),
    )
    .await;
    assert_eq!(drinks.status(), StatusCode::CREATED);
    let drinks_id = test::read_body_json::<Value, _>(drinks).await["id"]
        .as_str()
        .expect("id")
        .to_owned();

    let mains = post(
        &app,
        "/api/v1/catalog/categories",
        &cookie,
        json!({ "name": "Mains", "position": 1 }),
    )
    .await;
    assert_eq!(mains.status(), StatusCode::CREATED);
    let mains_id = test::read_body_json::<Value, _>(mains).await["id"]
        .as_str()
        .expect("id")
        .to_owned();

    // Items: one available, one toggled off, one later archived.
    let tea = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({
            "categoryId": drinks_id,
            "name": "Tea",
            "nameAr": "شاي",
            "priceCents": 500,
            "taxRateBps": 1000
        }),
    )
    .await;
    assert_eq!(tea.status(), StatusCode::CREATED);
    let tea_id = test::read_body_json::<Value, _>(tea).await["id"]
        .as_str()
        .expect("id")
        .to_owned();

    let coffee = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "categoryId": drinks_id, "name": "Coffee", "priceCents": 900 }),
    )
    .await;
    assert_eq!(coffee.status(), StatusCode::CREATED);
    let coffee_id = test::read_body_json::<Value, _>(coffee).await["id"]
        .as_str()
        .expect("id")
        .to_owned();

    let couscous = post(
        &app,
        "/api/v1/catalog/items",
        &cookie,
        json!({ "categoryId": mains_id, "name": "Couscous", "priceCents": 2500 }),
    )
    .await;
    assert_eq!(couscous.status(), StatusCode::CREATED);

    // Coffee goes out of stock but stays on the menu (greyed out by the client).
    let off = post(&app, "/api/v1/catalog/items", &cookie, json!({})).await;
    assert_eq!(off.status(), StatusCode::BAD_REQUEST); // sanity: route exists
    let toggled = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(format!("/api/v1/catalog/items/{coffee_id}").as_str())
            .insert_header(("cookie", cookie.as_str()))
            .set_json(json!({ "available": false }))
            .to_request(),
    )
    .await;
    assert_eq!(toggled.status(), StatusCode::OK);

    // Tea is archived and must disappear from the menu entirely.
    let archived = test::call_service(
        &app,
        test::TestRequest::delete()
            .uri(format!("/api/v1/catalog/items/{tea_id}").as_str())
            .insert_header(("cookie", cookie.as_str()))
            .to_request(),
    )
    .await;
    assert_eq!(archived.status(), StatusCode::OK);

    // The menu snapshot: categories by position, archived item hidden,
    // availability preserved for the client.
    let menu = get(&app, "/api/v1/menu", &cookie).await;
    assert_eq!(menu.status(), StatusCode::OK);
    let body: Value = test::read_body_json(menu).await;
    let categories = body["categories"].as_array().expect("categories array");
    assert_eq!(categories.len(), 2);
    assert_eq!(categories[0]["name"], "Mains");
    assert_eq!(categories[1]["name"], "Drinks");
    assert_eq!(categories[1]["name_ar"], "مشروبات");

    let drinks_items = categories[1]["items"].as_array().expect("items array");
    assert_eq!(drinks_items.len(), 1, "archived item must be hidden");
    assert_eq!(drinks_items[0]["name"], "Coffee");
    assert_eq!(drinks_items[0]["available"], false);
    assert_eq!(drinks_items[0]["price_cents"], 900);
    assert_eq!(drinks_items[0]["tax_rate_bps"], 0);

    let mains_items = categories[0]["items"].as_array().expect("items array");
    assert_eq!(mains_items.len(), 1);
    assert_eq!(mains_items[0]["name"], "Couscous");
    assert_eq!(mains_items[0]["price_cents"], 2500);
}

#[actix_web::test]
async fn menu_requires_catalog_read_session() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;

    let anonymous = test::call_service(
        &app,
        test::TestRequest::get().uri("/api/v1/menu").to_request(),
    )
    .await;
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn upload_accepts_valid_webp_and_serves_it_back() {
    upload_dir();
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let payload = webp_bytes();
    let uploaded = post_multipart(
        &app,
        "/api/v1/uploads",
        &cookie,
        multipart_body("file", "photo.webp", "image/webp", &payload),
    )
    .await;
    assert_eq!(uploaded.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(uploaded).await;
    let file = body["file"].as_str().expect("file name");
    assert!(file.ends_with(".webp"));
    assert_eq!(body["url"], format!("/uploads/{file}"));

    let served = get(&app, format!("/api/v1/uploads/{file}").as_str(), &cookie).await;
    assert_eq!(served.status(), StatusCode::OK);
    assert_eq!(
        served
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("image/webp")
    );
    let served_bytes = test::read_body(served).await;
    assert_eq!(served_bytes.to_vec(), payload);
}

#[actix_web::test]
async fn upload_rejects_non_webp_content() {
    upload_dir();
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let rejected = post_multipart(
        &app,
        "/api/v1/uploads",
        &cookie,
        multipart_body("file", "photo.png", "image/png", b"\x89PNG\r\n\x1a\nfake"),
    )
    .await;
    assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn upload_rejects_oversized_files() {
    upload_dir();
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let mut oversized = webp_bytes();
    oversized.resize(MAX_UPLOAD_BYTES + 1, 0);
    let rejected = post_multipart(
        &app,
        "/api/v1/uploads",
        &cookie,
        multipart_body("file", "big.webp", "image/webp", &oversized),
    )
    .await;
    assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn upload_and_read_require_session() {
    upload_dir();
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let anonymous = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/uploads")
            .insert_header((
                "content-type",
                format!("multipart/form-data; boundary={BOUNDARY}").as_str(),
            ))
            .set_payload(multipart_body(
                "file",
                "a.webp",
                "image/webp",
                &webp_bytes(),
            ))
            .to_request(),
    )
    .await;
    assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);

    let anonymous_read = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/uploads/00000000-0000-0000-0000-000000000000.webp")
            .to_request(),
    )
    .await;
    assert_eq!(anonymous_read.status(), StatusCode::UNAUTHORIZED);

    // Authenticated but missing file → 404; malformed names → 400.
    let missing = get(
        &app,
        "/api/v1/uploads/00000000-0000-0000-0000-000000000000.webp",
        &cookie,
    )
    .await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);

    let traversal = get(&app, "/api/v1/uploads/..%2F..%2Fetc%2Fpasswd", &cookie).await;
    assert!(
        traversal.status() == StatusCode::BAD_REQUEST
            || traversal.status() == StatusCode::NOT_FOUND,
        "traversal must not be served: {}",
        traversal.status()
    );
}
