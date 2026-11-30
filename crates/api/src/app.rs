//! Single place that wires middleware and routes. Used by both the server and tests.

use actix_session::SessionMiddleware;
use actix_session::storage::CookieSessionStore;
use actix_web::cookie::Key;
use actix_web::web;

use crate::{auth, catalog, health, kitchen, orders, payment, setup, users};

fn routes(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health::health_handler))
        .route("/setup", web::post().to(setup::setup_handler))
        .route("/auth/login", web::post().to(auth::login_handler))
        .route("/auth/pin", web::post().to(auth::login_handler))
        .route(
            "/auth/password",
            web::post().to(auth::password_login_handler),
        )
        .route("/auth/me", web::get().to(auth::me_handler))
        .route("/auth/logout", web::post().to(auth::logout_handler))
        .route("/whoami", web::get().to(auth::whoami_handler))
        .service(catalog::scope())
        .service(web::resource("/orders").route(web::post().to(orders::create_order)))
        .service(web::resource("/orders/{id}").route(web::get().to(orders::get_order)))
        .route("/orders/{id}/submit", web::post().to(orders::submit_order))
        .route("/kitchen/queue", web::get().to(kitchen::queue))
        .route("/kitchen/{id}/fire", web::post().to(kitchen::fire))
        .route("/kitchen/{id}/complete", web::post().to(kitchen::complete))
        .route("/orders/{id}/pay", web::post().to(payment::pay))
        .service(
            web::resource("/users")
                .route(web::get().to(users::list_users))
                .route(web::post().to(users::create_user)),
        )
        .service(web::resource("/users/{id}").route(web::patch().to(users::update_user)))
        .route("/users/{id}/pin/reset", web::post().to(users::reset_pin))
        .route("/roles", web::get().to(users::list_roles));
}

/// Register every route on a `ServiceConfig`. The caller supplies the shared
/// `DbPool` via `App::app_data` before calling this.
///
/// The M1 routes stay at the root for backward compatibility. The same routes
/// are also exposed under `/api/v1` for the parallel web client.
pub fn configure(cfg: &mut web::ServiceConfig, session_key: &[u8; 64]) {
    cfg.service(
        web::scope("")
            .wrap(SessionMiddleware::new(
                CookieSessionStore::default(),
                Key::from(session_key),
            ))
            .configure(routes)
            .service(web::scope("/api/v1").configure(routes)),
    );
}
