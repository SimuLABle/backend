use std::net::SocketAddr;

use axum::{Router, routing::get};

fn build_router() -> Router {
    Router::new().route("/", get(|| async { "Hello, backend!" }))
}

pub async fn start() {
    // build our application with a single route
    let app = build_router();

    // set the address for the server to listen on
    let addr: SocketAddr = "127.0.0.1:3000".parse().unwrap();

    // start the server
    println!("Server running on http://{}", addr);

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
