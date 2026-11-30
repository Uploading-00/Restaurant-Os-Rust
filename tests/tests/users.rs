mod common;

use actix_web::{http::StatusCode, test};
use common::{TestDb, app_for, bootstrap};
use serde_json::json;

#[actix_web::test]
async fn owner_can_list_create_update_user_and_roles() {
    let db = TestDb::new().await;
    let app = app_for(db.pool.clone()).await;
    let cookie = bootstrap(&app).await;

    let roles = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/roles")
            .insert_header(("cookie", cookie.as_str()))
            .to_request(),
    )
    .await;
    assert_eq!(roles.status(), StatusCode::OK);
    let roles: serde_json::Value = test::read_body_json(roles).await;
    assert!(
        roles
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["key"] == "owner")
    );

    let created = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/users")
            .insert_header(("cookie", cookie.as_str()))
            .set_json(json!({
                "displayName": "Cashier One",
                "pin": "4321",
                "roleKeys": ["cashier"]
            }))
            .to_request(),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created: serde_json::Value = test::read_body_json(created).await;
    let user_id = created["id"].as_str().unwrap();

    let listed = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/users")
            .insert_header(("cookie", cookie.as_str()))
            .to_request(),
    )
    .await;
    assert_eq!(listed.status(), StatusCode::OK);
    let listed: serde_json::Value = test::read_body_json(listed).await;
    assert!(
        listed
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["id"] == user_id)
    );

    let updated = test::call_service(
        &app,
        test::TestRequest::patch()
            .uri(&format!("/api/v1/users/{user_id}"))
            .insert_header(("cookie", cookie.as_str()))
            .set_json(json!({ "displayName": "Cashier Updated", "isActive": false }))
            .to_request(),
    )
    .await;
    assert_eq!(updated.status(), StatusCode::OK);
    let updated: serde_json::Value = test::read_body_json(updated).await;
    assert_eq!(updated["displayName"], "Cashier Updated");
    assert_eq!(updated["isActive"], false);

    let reset = test::call_service(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/users/{user_id}/pin/reset"))
            .insert_header(("cookie", cookie.as_str()))
            .set_json(json!({ "pin": "9876" }))
            .to_request(),
    )
    .await;
    assert_eq!(reset.status(), StatusCode::OK);
}
