use actix_web::{App, HttpServer, web};
use ros_api::app::configure;
use ros_api::config::Config;
use ros_db::{build_pool, run_migrations};

fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env().expect("valid configuration");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("multi-threaded runtime");

    runtime.block_on(async move {
        run_migrations(&config.database_url)
            .await
            .expect("apply database migrations");
        let pool = build_pool(&config.database_url)
            .await
            .expect("build database pool");
        let session_key = config.session_key;

        tracing::info!("listening on {}", config.bind_addr);
        HttpServer::new(move || {
            App::new()
                .app_data(web::Data::new(pool.clone()))
                .configure(|cfg| configure(cfg, &session_key))
        })
        .bind(&config.bind_addr)?
        .run()
        .await
    })
}
