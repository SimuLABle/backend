use std::{net::SocketAddr, sync::Arc};

use axum::{Router, routing::get};
use sea_orm::DatabaseConnection;

mod db;
pub(crate) mod error;
pub(crate) mod users;

#[derive(Clone)]
pub(crate) struct AppState {
    db: DatabaseConnection,
}

fn build_router(state: Arc<AppState>) -> Router {
    let router = Router::new()
        .route("/", get(|| async { "Hello, backend!" }))
        .merge(users::router())
        .with_state(state);

    Router::new().nest("/api", router)
}

pub async fn start() {
    let state = Arc::new(AppState {
        db: db::connect().await.unwrap(),
    });

    // build our application with a single route
    let app = build_router(state);

    // set the address for the server to listen on
    let addr: SocketAddr = "127.0.0.1:3000".parse().unwrap();

    // start the server
    println!("Server running on http://{}", addr);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
