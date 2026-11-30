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

async fn create_item(app: &impl TestService, cookie: &str, price_cents: i64) -> String {
    let response = post(
        app,
        "/api/v1/catalog/items",
        cookie,
        json!({ "name": "Core Item", "priceCents": price_cents }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    body["id"].as_str().unwrap().to_owned()
}

#[actix_web::test]
async fn quote_create_list_get_and_pay_contract() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;
    let item_id = create_item(&app, &cookie, 1250).await;
    let lines = json!([{ "itemId": item_id, "quantity": 2 }]);

    let quote = post(
        &app,
        "/api/v1/orders/quote",
        &cookie,
        json!({ "lines": lines }),
    )
    .await;
    assert_eq!(quote.status(), StatusCode::OK);
    let quote: Value = test::read_body_json(quote).await;
    assert_eq!(quote["subtotal_cents"], 2500);
    assert_eq!(quote["tax_cents"], 0);
    assert_eq!(quote["total_cents"], 2500);

    let first = post(
        &app,
        "/api/v1/orders",
        &cookie,
        json!({
            "idempotencyKey": "cash-001",
            "lines": [{ "itemId": item_id, "quantity": 2 }]
        }),
    )
    .await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let first: Value = test::read_body_json(first).await;
    let order_id = first["id"].as_str().unwrap().to_owned();

    let repeated = post(
        &app,
        "/api/v1/orders",
        &cookie,
        json!({
            "idempotencyKey": "cash-001",
            "lines": [{ "itemId": item_id, "quantity": 99 }]
        }),
    )
    .await;
    assert_eq!(repeated.status(), StatusCode::OK);
    let repeated: Value = test::read_body_json(repeated).await;
    assert_eq!(repeated["id"], order_id);

    let list = get(&app, "/api/v1/orders", &cookie).await;
    assert_eq!(list.status(), StatusCode::OK);
    let list: Value = test::read_body_json(list).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["id"], order_id);

    let detail = get(&app, &format!("/api/v1/orders/{order_id}"), &cookie).await;
    assert_eq!(detail.status(), StatusCode::OK);
    let detail: Value = test::read_body_json(detail).await;
    assert_eq!(detail["status"], "draft");

    let pay = post(
        &app,
        &format!("/api/v1/orders/{order_id}/pay"),
        &cookie,
        json!({}),
    )
    .await;
    assert_eq!(pay.status(), StatusCode::CONFLICT);
}
