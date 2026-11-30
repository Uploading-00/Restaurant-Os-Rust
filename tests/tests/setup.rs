mod common;

use actix_web::{App, http::StatusCode, test, web};
use common::TestDb;
use ros_api::app::configure;
use serde_json::json;

#[actix_web::test]
async fn setup_creates_restaurant_and_owner_once() {
    let db = TestDb::new().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(db.pool.clone()))
            .configure(|cfg| configure(cfg, &[7u8; 64])),
    )
    .await;

    let payload = json!({
        "restaurant_name": "Dar Test",
        "branch_name": "Main",
        "owner_name": "Owner",
        "pin": "1234"
    });

    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/setup")
            .set_json(&payload)
            .to_request(),
    )
    .await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let body: serde_json::Value = test::read_body_json(response).await;
    assert!(body["restaurant_id"].as_str().is_some());
    assert!(body["branch_id"].as_str().is_some());
    assert!(body["user_id"].as_str().is_some());

    let duplicate = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/setup")
            .set_json(&payload)
            .to_request(),
    )
    .await;
    assert_eq!(duplicate.status(), StatusCode::CONFLICT);
}
