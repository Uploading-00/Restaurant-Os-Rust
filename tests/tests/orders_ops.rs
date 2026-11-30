mod common;

use actix_web::{http::StatusCode, test};
use common::{TestDb, TestService, app_for, bootstrap};
use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::RunQueryDsl;
use ros_db::schema::{audit_log, kitchen_queue, orders};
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

async fn create_item(app: &impl TestService, cookie: &str, name: &str, price_cents: i64) -> String {
    let created = post(
        app,
        "/api/v1/catalog/items",
        cookie,
        json!({ "name": name, "priceCents": price_cents }),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(created).await;
    body["id"].as_str().unwrap().to_owned()
}

async fn create_order(app: &impl TestService, cookie: &str, item_id: &str) -> String {
    let created = post(
        app,
        "/api/v1/orders",
        cookie,
        json!({ "lines": [{ "itemId": item_id, "quantity": 2 }] }),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(created).await;
    body["id"].as_str().unwrap().to_owned()
}

#[actix_web::test]
async fn void_split_reprint_complete_and_refund_contract() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;
    let item_id = create_item(&app, &cookie, "Ops Tea", 1250).await;

    let voided_id = create_order(&app, &cookie, &item_id).await;
    let voided = post(
        &app,
        &format!("/api/v1/orders/{voided_id}/void"),
        &cookie,
        json!({ "reason": "customer cancelled" }),
    )
    .await;
    assert_eq!(voided.status(), StatusCode::OK);
    let voided: Value = test::read_body_json(voided).await;
    assert_eq!(voided["status"], "voided");
    assert_eq!(
        post(
            &app,
            &format!("/api/v1/orders/{voided_id}/void"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    let split_id = create_order(&app, &cookie, &item_id).await;
    let split = post(
        &app,
        &format!("/api/v1/orders/{split_id}/split"),
        &cookie,
        json!({
            "lines": [{ "itemId": item_id, "quantity": 1 }]
        }),
    )
    .await;
    assert_eq!(split.status(), StatusCode::OK);
    let split: Value = test::read_body_json(split).await;
    assert_ne!(split["originalId"], split["splitOrderId"]);
    assert_eq!(split["originalStatus"], "draft");

    let reprint = post(
        &app,
        &format!("/api/v1/orders/{split_id}/reprint"),
        &cookie,
        json!({}),
    )
    .await;
    assert_eq!(reprint.status(), StatusCode::OK);
    let reprint: Value = test::read_body_json(reprint).await;
    assert_eq!(reprint["reprinted"], true);

    let paid_id = create_order(&app, &cookie, &item_id).await;
    assert_eq!(
        post(
            &app,
            &format!("/api/v1/orders/{paid_id}/submit"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let mut conn = db.pool.get().await.unwrap();
    let queue_id: uuid::Uuid = kitchen_queue::table
        .filter(kitchen_queue::order_id.eq(uuid::Uuid::parse_str(&paid_id).unwrap()))
        .select(kitchen_queue::id)
        .first(&mut conn)
        .await
        .unwrap();
    drop(conn);

    assert_eq!(
        post(
            &app,
            &format!("/api/v1/kitchen/{queue_id}/fire"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::OK
    );
    assert_eq!(
        post(
            &app,
            &format!("/api/v1/kitchen/{queue_id}/complete"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::OK
    );
    assert_eq!(
        post(
            &app,
            &format!("/api/v1/orders/{paid_id}/pay"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let refund = post(
        &app,
        &format!("/api/v1/orders/{paid_id}/refund"),
        &cookie,
        json!({ "reason": "wrong item" }),
    )
    .await;
    assert_eq!(refund.status(), StatusCode::OK);
    let refund: Value = test::read_body_json(refund).await;
    assert_eq!(refund["status"], "refunded");

    let complete = post(
        &app,
        &format!("/api/v1/orders/{paid_id}/complete"),
        &cookie,
        json!({}),
    )
    .await;
    assert_eq!(complete.status(), StatusCode::CONFLICT);

    let complete_id = create_order(&app, &cookie, &item_id).await;
    let mut conn = db.pool.get().await.unwrap();
    diesel::update(
        orders::table.filter(orders::id.eq(uuid::Uuid::parse_str(&complete_id).unwrap())),
    )
    .set(orders::status.eq("paid"))
    .execute(&mut conn)
    .await
    .unwrap();
    drop(conn);
    let complete = post(
        &app,
        &format!("/api/v1/orders/{complete_id}/complete"),
        &cookie,
        json!({}),
    )
    .await;
    assert_eq!(complete.status(), StatusCode::OK);
    let complete: Value = test::read_body_json(complete).await;
    assert_eq!(complete["status"], "completed");

    let mut conn = db.pool.get().await.unwrap();
    let ops_audits: i64 = audit_log::table
        .filter(audit_log::action.eq("orders.voided"))
        .count()
        .get_result(&mut conn)
        .await
        .unwrap();
    assert!(ops_audits >= 1);
}
