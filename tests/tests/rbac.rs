mod common;

use actix_web::{App, http::StatusCode, test, web};
use common::TestDb;
use diesel::ExpressionMethods;
use diesel::QueryDsl;
use diesel_async::RunQueryDsl;
use ros_api::app::configure;
use ros_db::schema::role_permissions;
use serde_json::json;

fn cookie_from(response: &actix_web::dev::ServiceResponse) -> String {
    response
        .headers()
        .get("set-cookie")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .expect("session cookie")
        .to_owned()
}

async fn whoami(
    app: &impl actix_web::dev::Service<
        actix_http::Request,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
    cookie: Option<&str>,
) -> actix_web::dev::ServiceResponse {
    let mut request = test::TestRequest::get().uri("/whoami");
    if let Some(cookie) = cookie {
        request = request.insert_header(("cookie", cookie));
    }
    test::call_service(app, request.to_request()).await
}

#[actix_web::test]
async fn protected_route_denies_anonymous_and_allows_granted_permission() {
    let db = TestDb::new().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(db.pool.clone()))
            .configure(|cfg| configure(cfg, &[3u8; 64])),
    )
    .await;

    test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/setup")
            .set_json(json!({
                "restaurant_name": "Dar RBAC",
                "branch_name": "Main",
                "owner_name": "Owner",
                "pin": "1234"
            }))
            .to_request(),
    )
    .await;

    assert_eq!(whoami(&app, None).await.status(), StatusCode::UNAUTHORIZED);

    let login = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/login")
            .set_json(json!({ "pin": "1234" }))
            .to_request(),
    )
    .await;
    assert_eq!(login.status(), StatusCode::OK);
    let cookie = cookie_from(&login);

    let allowed = whoami(&app, Some(&cookie)).await;
    assert_eq!(allowed.status(), StatusCode::OK);

    // Permissions are read from the database on every request.
    let mut conn = db.pool.get().await.unwrap();
    diesel::delete(role_permissions::table.filter(role_permissions::role.eq("owner")))
        .execute(&mut conn)
        .await
        .unwrap();

    assert_eq!(
        whoami(&app, Some(&cookie)).await.status(),
        StatusCode::FORBIDDEN
    );
}

#[actix_web::test]
async fn locked_user_is_rejected_even_with_a_valid_session() {
    let db = TestDb::new().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(db.pool.clone()))
            .configure(|cfg| configure(cfg, &[4u8; 64])),
    )
    .await;

    test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/setup")
            .set_json(json!({
                "restaurant_name": "Dar Lock",
                "branch_name": "Main",
                "owner_name": "Owner",
                "pin": "1234"
            }))
            .to_request(),
    )
    .await;

    let login = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/auth/login")
            .set_json(json!({ "pin": "1234" }))
            .to_request(),
    )
    .await;
    let cookie = cookie_from(&login);

    for _ in 0..5 {
        test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/auth/login")
                .set_json(json!({ "pin": "0000" }))
                .to_request(),
        )
        .await;
    }

    assert_eq!(
        whoami(&app, Some(&cookie)).await.status(),
        StatusCode::UNAUTHORIZED
    );
}
