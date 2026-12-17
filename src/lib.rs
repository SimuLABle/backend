use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Router,
    http::{HeaderName, HeaderValue, Method, header},
    routing::get,
};
use better_auth::integrations::axum::AxumIntegration;
use sea_orm::DatabaseConnection;

use auth::Auth;
use secrecy::ExposeSecret;
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::config::{AppConfig, InitConfig};

pub(crate) mod auth;
pub(crate) mod config;
mod db;
pub(crate) mod error;
pub(crate) mod role;
pub(crate) mod users;

#[derive(Clone)]
pub(crate) struct AppState {
    #[expect(dead_code)]
    config: AppConfig,
    db: DatabaseConnection,
    auth: Arc<Auth>,
}

fn cors_layer(config: &InitConfig) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(AllowOrigin::list(vec![
            HeaderValue::from_str(&config.frontend_origin).unwrap(),
            HeaderValue::from_str(&config.engine_service_origin).unwrap(),
        ]))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            HeaderName::from_static("x-xsrf-token"),
        ])
        .allow_credentials(true)
        .max_age(Duration::from_secs(600))
}

#[inline]
fn build_addr(config: &InitConfig) -> SocketAddr {
    format!("{}:{}", config.binding_addr, config.port)
        .parse()
        .expect("BIND_ADDR:PORT must be a valid socket address, e.g. 127.0.0.1:3000")
}

fn build_router(state: Arc<AppState>, config: &InitConfig) -> Router {
    let auth_router = state
        .auth
        .clone()
        .axum_router_with_state()
        .with_state(state.auth.clone());

    let router = Router::new()
        .route("/", get(|| async { "Hello, backend!" }))
        .nest("/users", users::router())
        .nest("/auth", auth_router)
        .with_state(state);

    Router::new().nest("/api", router).layer(cors_layer(config))
}

pub async fn start() {
    // load default .env
    let _ = dotenvy::dotenv();
    let _ = dotenvy::from_filename_override(".env.local");

    tracing_subscriber::fmt::init();

    let init_config = config::InitConfig::load().unwrap();
    let config = config::AppConfig::load().unwrap().unwrap();

    let db = db::connect(&config.database).await.unwrap();

    let auth = auth::build(
        db.clone(),
        config.app_secret.expose_secret(),
        &config.oauth,
        &init_config.base_url,
        &init_config.frontend_origin,
        &init_config.engine_service_origin,
    )
    .await
    .unwrap();

    let state = Arc::new(AppState { config, db, auth });

    // build our application with the router
    let app = build_router(state, &init_config);

    // set the address for the server to listen on
    let addr = build_addr(&init_config);

    // start the server
    println!("Server running on http://{addr}");

    // run our app with hyper
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
