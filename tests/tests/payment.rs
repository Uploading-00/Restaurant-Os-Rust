mod common;

use actix_web::{http::StatusCode, test};
use common::{TestDb, TestService, app_for, bootstrap};
use diesel::QueryDsl;
use diesel_async::RunQueryDsl;
use ros_db::schema::ledger_entries;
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

#[actix_web::test]
async fn payment_closes_order_with_balanced_ledger() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let item: Value = test::read_body_json(
        post(
            &app,
            "/catalog/items",
            &cookie,
            json!({ "name": "Cake", "price_cents": 1750 }),
        )
        .await,
    )
    .await;
    let order: Value = test::read_body_json(
        post(
            &app,
            "/orders",
            &cookie,
            json!({ "lines": [{"item_id": item["id"], "quantity": 1}] }),
        )
        .await,
    )
    .await;
    let order_id = order["id"].as_str().unwrap();

    post(
        &app,
        &format!("/orders/{order_id}/submit"),
        &cookie,
        json!({}),
    )
    .await;

    let queue: Value = test::read_body_json(
        test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/kitchen/queue?station=main")
                .insert_header(("cookie", cookie.as_str()))
                .to_request(),
        )
        .await,
    )
    .await;
    let queue_id = queue[0]["id"].as_str().unwrap();
    post(
        &app,
        &format!("/kitchen/{queue_id}/fire"),
        &cookie,
        json!({}),
    )
    .await;
    post(
        &app,
        &format!("/kitchen/{queue_id}/complete"),
        &cookie,
        json!({}),
    )
    .await;

    let paid = post(&app, &format!("/orders/{order_id}/pay"), &cookie, json!({})).await;
    assert_eq!(paid.status(), StatusCode::OK);
    let paid: Value = test::read_body_json(paid).await;
    assert_eq!(paid["status"], "paid");

    assert_eq!(
        post(&app, &format!("/orders/{order_id}/pay"), &cookie, json!({}),)
            .await
            .status(),
        StatusCode::CONFLICT
    );

    let mut conn = db.pool.get().await.unwrap();
    let entries: Vec<(String, i64)> = ledger_entries::table
        .select((ledger_entries::direction, ledger_entries::amount_cents))
        .load(&mut conn)
        .await
        .unwrap();
    assert_eq!(entries.len(), 2);
    let debits: i64 = entries
        .iter()
        .filter(|(direction, _)| direction == "debit")
        .map(|(_, amount)| amount)
        .sum();
    let credits: i64 = entries
        .iter()
        .filter(|(direction, _)| direction == "credit")
        .map(|(_, amount)| amount)
        .sum();
    assert_eq!(debits, 1750);
    assert_eq!(credits, debits);
}
