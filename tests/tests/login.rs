mod common;

use actix_web::{App, http::StatusCode, test, web};
use common::TestDb;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use ros_api::app::configure;
use ros_db::schema::{sessions, users};
use serde_json::json;

async fn app_with_setup(
    db: &TestDb,
) -> impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
> {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(db.pool.clone()))
            .configure(|cfg| configure(cfg, &[9u8; 64])),
    )
    .await;

    let response = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/setup")
            .set_json(json!({
                "restaurant_name": "Dar Login",
                "branch_name": "Main",
                "owner_name": "Owner",
                "pin": "1234"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    app
}

async fn pin_attempt(
    app: &impl actix_web::dev::Service<
        actix_http::Request,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
    pin: &str,
) -> actix_web::dev::ServiceResponse {
    test::call_service(
        app,
        test::TestRequest::post()
            .uri("/auth/login")
            .set_json(json!({ "pin": pin }))
            .to_request(),
    )
    .await
}

#[actix_web::test]
async fn correct_pin_sets_httponly_cookie_and_creates_session() {
    let db = TestDb::new().await;
    let app = app_with_setup(&db).await;

    let response = pin_attempt(&app, "1234").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .headers()
            .get("set-cookie")
            .and_then(|value| value.to_str().ok())
            .map(|value| value.to_ascii_lowercase().contains("httponly"))
            .unwrap_or(false)
    );

    let body: serde_json::Value = test::read_body_json(response).await;
    assert!(body["user"]["id"].as_str().is_some());
    assert_eq!(body["user"]["roles"][0], "owner");

    let mut conn = db.pool.get().await.unwrap();
    let count: i64 = sessions::table.count().get_result(&mut conn).await.unwrap();
    assert_eq!(count, 1);
}

#[actix_web::test]
async fn wrong_pin_is_unauthorized_and_five_failures_lock_the_account() {
    let db = TestDb::new().await;
    let app = app_with_setup(&db).await;

    for _ in 0..5 {
        assert_eq!(
            pin_attempt(&app, "0000").await.status(),
            StatusCode::UNAUTHORIZED
        );
    }
    // A correct PIN is rejected once the account is locked.
    assert_eq!(
        pin_attempt(&app, "1234").await.status(),
        StatusCode::UNAUTHORIZED
    );

    let mut conn = db.pool.get().await.unwrap();
    let (attempts, locked): (i32, Option<chrono::DateTime<chrono::Utc>>) = users::table
        .select((users::failed_attempts, users::locked_until))
        .get_result(&mut conn)
        .await
        .unwrap();
    assert_eq!(attempts, 5);
    assert!(locked.is_some());
}
