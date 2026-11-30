mod common;

use actix_web::{App, http::StatusCode, test, web};
use common::TestDb;
use ros_api::health::health_handler;

#[actix_web::test]
async fn health_reports_database_up() {
    let db = TestDb::new().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(db.pool.clone()))
            .route("/health", web::get().to(health_handler)),
    )
    .await;

    let response =
        test::call_service(&app, test::TestRequest::get().uri("/health").to_request()).await;

    assert_eq!(response.status(), StatusCode::OK);
    let body: serde_json::Value = test::read_body_json(response).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["db"], "up");
}

#[actix_web::test]
async fn health_is_available_under_api_v1_scope() {
    let db = TestDb::new().await;
    let app = common::app_for(db.pool.clone()).await;

    for uri in ["/health", "/api/v1/health"] {
        let response =
            test::call_service(&app, test::TestRequest::get().uri(uri).to_request()).await;
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
        let body: serde_json::Value = test::read_body_json(response).await;
        assert_eq!(body["status"], "ok", "{uri}");
        assert_eq!(body["db"], "up", "{uri}");
    }
}
