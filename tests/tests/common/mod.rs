//! Isolated PostgreSQL fixture: every test gets its own schema.
// Each integration test binary includes this module; helpers unused by that
// particular binary are intentional.
#![allow(dead_code)]

use actix_web::{App, test, web};
use diesel::sql_query;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use ros_db::{DbPool, build_pool, run_migrations};

pub struct TestDb {
    pub pool: DbPool,
    schema: String,
    admin_url: String,
}

impl TestDb {
    /// Must be called from inside an async test: no nested runtime is created.
    pub async fn new() -> Self {
        let admin_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must point at the Rust test PostgreSQL instance");
        let schema = format!("test_{}", uuid::Uuid::new_v4().simple());

        let mut admin = AsyncPgConnection::establish(&admin_url)
            .await
            .expect("connect to test database");
        sql_query(format!("CREATE SCHEMA {schema}"))
            .execute(&mut admin)
            .await
            .expect("create test schema");

        let separator = if admin_url.contains('?') { '&' } else { '?' };
        let test_url = format!("{admin_url}{separator}options=-c%20search_path%3D{schema}");
        run_migrations(&test_url).await.expect("run migrations");
        let pool = build_pool(&test_url).await.expect("build test pool");

        Self {
            pool,
            schema,
            admin_url,
        }
    }
}

/// A service shape shared by all integration tests.
pub trait TestService:
    actix_web::dev::Service<
        actix_http::Request,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >
{
}

impl<T> TestService for T where
    T: actix_web::dev::Service<
            actix_http::Request,
            Response = actix_web::dev::ServiceResponse,
            Error = actix_web::Error,
        >
{
}

/// Build the real application on a test database.
pub async fn app_for(pool: DbPool) -> impl TestService {
    test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(|cfg| ros_api::app::configure(cfg, &[11u8; 64])),
    )
    .await
}

/// Run `/setup` then `/auth/login` and return the session cookie header.
pub async fn bootstrap(app: &impl TestService) -> String {
    let setup = test::call_service(
        app,
        test::TestRequest::post()
            .uri("/setup")
            .set_json(serde_json::json!({
                "restaurant_name": "Dar Test",
                "branch_name": "Main",
                "owner_name": "Owner",
                "pin": "1234"
            }))
            .to_request(),
    )
    .await;
    assert_eq!(setup.status(), 201, "setup failed");

    let login = test::call_service(
        app,
        test::TestRequest::post()
            .uri("/auth/login")
            .set_json(serde_json::json!({ "pin": "1234" }))
            .to_request(),
    )
    .await;
    assert_eq!(login.status(), 200, "login failed");
    login
        .headers()
        .get("set-cookie")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .expect("session cookie")
        .to_owned()
}

impl Drop for TestDb {
    fn drop(&mut self) {
        let url = self.admin_url.clone();
        let schema = self.schema.clone();
        // Tests drop the fixture inside their async runtime; schedule cleanup
        // there instead of nesting a second runtime.
        tokio::spawn(async move {
            if let Ok(mut admin) = AsyncPgConnection::establish(&url).await {
                let _ = sql_query(format!("DROP SCHEMA IF EXISTS {schema} CASCADE"))
                    .execute(&mut admin)
                    .await;
            }
        });
    }
}
