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

#[actix_web::test]
async fn kitchen_transitions_are_ordered() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let item = post(
        &app,
        "/catalog/items",
        &cookie,
        json!({ "name": "Tea", "price_cents": 500 }),
    )
    .await;
    let item: Value = test::read_body_json(item).await;

    let order = post(
        &app,
        "/orders",
        &cookie,
        json!({ "lines": [{"item_id": item["id"], "quantity": 1}] }),
    )
    .await;
    let order: Value = test::read_body_json(order).await;

    assert_eq!(
        post(
            &app,
            &format!("/orders/{}/submit", order["id"].as_str().unwrap()),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::OK
    );

    let queue = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/kitchen/queue?station=main")
            .insert_header(("cookie", cookie.as_str()))
            .to_request(),
    )
    .await;
    assert_eq!(queue.status(), StatusCode::OK);
    let queue: Value = test::read_body_json(queue).await;
    assert_eq!(queue.as_array().unwrap().len(), 1);
    assert_eq!(queue[0]["status"], "queued");
    let queue_id = queue[0]["id"].as_str().unwrap().to_owned();

    assert_eq!(
        post(
            &app,
            &format!("/kitchen/{queue_id}/complete"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    let fired = post(
        &app,
        &format!("/kitchen/{queue_id}/fire"),
        &cookie,
        json!({}),
    )
    .await;
    assert_eq!(fired.status(), StatusCode::OK);
    let fired: Value = test::read_body_json(fired).await;
    assert_eq!(fired["status"], "fired");

    assert_eq!(
        post(
            &app,
            &format!("/kitchen/{queue_id}/fire"),
            &cookie,
            json!({}),
        )
        .await
        .status(),
        StatusCode::CONFLICT
    );

    let completed = post(
        &app,
        &format!("/kitchen/{queue_id}/complete"),
        &cookie,
        json!({}),
    )
    .await;
    assert_eq!(completed.status(), StatusCode::OK);
    let completed: Value = test::read_body_json(completed).await;
    assert_eq!(completed["status"], "completed");
}
