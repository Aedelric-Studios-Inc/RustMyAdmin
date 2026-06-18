mod auth;
mod cms;
mod config;
mod db;
mod handlers;
mod ui;
mod website;

use axum::{routing::{get, post}, Router};
use http::{HeaderValue, header};
use tower_http::{
    compression::CompressionLayer,
    services::ServeDir,
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tower_sessions::{MemoryStore, SessionManagerLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use std::time::Duration;

use crate::{config::AppConfig, db::Db};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: Db,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "rust_my_admin=info,tower_http=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::load()?;
    let db = Db::connect(
        &config.database_url,
        config.min_connections,
        config.max_connections,
        config.default_query_limit,
        config.max_query_limit,
    ).await?;
    let state = AppState { config: config.clone(), db };

    let session_layer = SessionManagerLayer::new(MemoryStore::default())
        .with_secure(false); // Put behind HTTPS and set true when using a persistent store in production.

    let security_headers = tower::ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::if_not_present(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")))
        .layer(SetResponseHeaderLayer::if_not_present(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY")))
        .layer(SetResponseHeaderLayer::if_not_present(header::REFERRER_POLICY, HeaderValue::from_static("same-origin")))
        .layer(SetResponseHeaderLayer::if_not_present(header::CACHE_CONTROL, HeaderValue::from_static("no-store")));

    let app = Router::new()
        .route("/health", get(handlers::health))
        .route("/", get(handlers::index))
        .route("/admin", get(handlers::admin_home))
        .route("/login", get(handlers::login_page).post(handlers::login_post))
        .route("/logout", get(handlers::logout))
        .route("/db/:database", get(handlers::db_tables))
        .route("/db/:database/table/:table", get(handlers::table_columns))
        .route("/db/:database/table/:table/browse", get(handlers::browse_table))
        .route("/sql", post(handlers::run_sql))
        .route("/wordpress/posts", get(handlers::wordpress_posts))
        .route("/wordpress/pages", get(handlers::wordpress_pages))
        .route("/site", get(handlers::site_dashboard))
        .route("/site/pages", get(handlers::site_pages))
        .route("/site/pages/new", get(handlers::site_page_new).post(handlers::site_page_save))
        .route("/site/pages/:id/edit", get(handlers::site_page_edit).post(handlers::site_page_save))
        .route("/site/settings", get(handlers::site_settings).post(handlers::site_settings_save))
        .route("/site/publish", post(handlers::site_publish))
        .nest_service("/static", ServeDir::new("static"))
        .layer(security_headers)
        .layer(CompressionLayer::new())
        .layer(TimeoutLayer::new(Duration::from_secs(20)))
        .layer(TraceLayer::new_for_http())
        .layer(session_layer)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.bind).await?;
    tracing::info!("RustMyAdmin listening on http://{}", config.bind);
    axum::serve(listener, app).await?;
    Ok(())
}
