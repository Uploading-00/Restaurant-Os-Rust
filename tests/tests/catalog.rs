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
async fn categories_and_items_round_trip_with_validation() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let category = post(
        &app,
        "/catalog/categories",
        &cookie,
        json!({ "name": "Drinks" }),
    )
    .await;
    assert_eq!(category.status(), StatusCode::CREATED);
    let category_body: Value = test::read_body_json(category).await;
    let category_id = category_body["id"].as_str().unwrap().to_owned();

    let listed = get(&app, "/catalog/categories", &cookie).await;
    assert_eq!(listed.status(), StatusCode::OK);
    let listed: Value = test::read_body_json(listed).await;
    assert_eq!(listed.as_array().unwrap().len(), 1);

    let item = post(
        &app,
        "/catalog/items",
        &cookie,
        json!({ "name": "Coffee", "category_id": category_id, "price_cents": 1250 }),
    )
    .await;
    assert_eq!(item.status(), StatusCode::CREATED);
    let item_body: Value = test::read_body_json(item).await;
    assert_eq!(item_body["price_cents"], 1250);

    let items = get(&app, "/catalog/items", &cookie).await;
    let items: Value = test::read_body_json(items).await;
    assert_eq!(items[0]["name"], "Coffee");

    assert_eq!(
        post(
            &app,
            "/catalog/items",
            &cookie,
            json!({ "name": "Bad", "price_cents": -1 }),
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post(
            &app,
            "/catalog/items",
            &cookie,
            json!({ "name": "  ", "price_cents": 100 }),
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );
}

#[actix_web::test]
async fn catalog_requires_authentication() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let response = test::call_service(
        &app,
        test::TestRequest::get().uri("/catalog/items").to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
