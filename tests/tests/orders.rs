mod common;

use actix_web::{http::StatusCode, test};
use common::{TestDb, TestService, app_for, bootstrap};
use diesel::QueryDsl;
use diesel_async::RunQueryDsl;
use ros_db::schema::{audit_log, kitchen_queue};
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

async fn new_item(app: &impl TestService, cookie: &str, price_cents: i64) -> String {
    let response = post(
        app,
        "/catalog/items",
        cookie,
        json!({ "name": format!("Item {price_cents}"), "price_cents": price_cents }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    body["id"].as_str().unwrap().to_owned()
}

#[actix_web::test]
async fn order_snapshots_prices_and_writes_audit_in_one_transaction() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;
    let item_id = new_item(&app, &cookie, 1250).await;

    let response = post(
        &app,
        "/orders",
        &cookie,
        json!({ "lines": [{"item_id": item_id, "quantity": 2}] }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["status"], "draft");
    assert_eq!(body["subtotal_cents"], 2500);
    assert_eq!(body["tax_cents"], 0);
    assert_eq!(body["total_cents"], 2500);

    let mut conn = db.pool.get().await.unwrap();
    let audits: i64 = audit_log::table
        .count()
        .get_result(&mut conn)
        .await
        .unwrap();
    assert!(audits >= 2, "setup + order audit rows expected");
}

#[actix_web::test]
async fn submitting_an_order_fills_the_kitchen_queue_once() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;
    let item_id = new_item(&app, &cookie, 900).await;

    let created = post(
        &app,
        "/orders",
        &cookie,
        json!({ "lines": [{"item_id": item_id, "quantity": 1}] }),
    )
    .await;
    let order: Value = test::read_body_json(created).await;
    let order_id = order["id"].as_str().unwrap();

    let submitted = post(
        &app,
        &format!("/orders/{order_id}/submit"),
        &cookie,
        json!({}),
    )
    .await;
    assert_eq!(submitted.status(), StatusCode::OK);
    let submitted: Value = test::read_body_json(submitted).await;
    assert_eq!(submitted["status"], "submitted");

    assert_eq!(
        post(
            &app,
            &format!("/orders/{order_id}/submit"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    let mut conn = db.pool.get().await.unwrap();
    let queued: i64 = kitchen_queue::table
        .count()
        .get_result(&mut conn)
        .await
        .unwrap();
    assert_eq!(queued, 1);
}
