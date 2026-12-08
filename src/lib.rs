use std::{net::SocketAddr, sync::Arc};

use axum::{Router, routing::get};
use better_auth::integrations::axum::AxumIntegration;
use sea_orm::DatabaseConnection;

use auth::Auth;
use secrecy::ExposeSecret;

use crate::config::AppConfig;

pub(crate) mod auth;
pub(crate) mod config;
mod db;
pub(crate) mod error;
pub(crate) mod role;
pub(crate) mod users;

#[derive(Clone)]
pub(crate) struct AppState {
    config: AppConfig,
    db: DatabaseConnection,
    auth: Arc<Auth>,
}

fn build_addr() -> SocketAddr {
    let host: String = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port: String = std::env::var("BACKEND_PORT").unwrap_or_else(|_| "3000".to_owned());

    format!("{}:{}", host, port)
        .parse()
        .expect("BIND_ADDR:BACKEND_PORT must be a valid socket address, e.g. 127.0.0.1:3000")
}

fn build_router(state: Arc<AppState>) -> Router {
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

    Router::new().nest("/api", router)
}

pub async fn start() {
    // load default .env
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt::init();

    let config = config::AppConfig::load().unwrap();

    // set the address for the server to listen on
    let addr = build_addr();

    let db = db::connect(&config.database).await.unwrap();

    let auth = auth::build(
        db.clone(),
        config.app_secret.expose_secret(),
        format!("http://{addr}").as_str(),
    )
    .await
    .unwrap();

    let state = Arc::new(AppState { config, db, auth });

    // build our application with the router
    let app = build_router(state);

    // start the server
    println!("Server running on http://{}", addr);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
