mod config;
mod controllers;
mod errors;
mod helpers;
mod routes;
use crate::config::CONFIG;
use axum::Router;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

#[tokio::main]
async fn main() {
    // Load environment variables from a .env file if present
    dotenvy::dotenv().ok();

    let _logging_guard = helpers::logging::init_logging();

    run_server().await;
}

async fn run_server() {
    let app = Router::new()
        .nest("/api", routes::router())
        .fallback(helpers::not_found::handler_404)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind(&CONFIG.host).await.unwrap();
    tracing::info!(
        "bound to {} (use {} to call APIs)",
        listener.local_addr().unwrap(),
        CONFIG.host
    );
    axum::serve(listener, app).await.unwrap();
}
