mod config;
mod controllers;
mod helpers;
mod routes;
use crate::config::CONFIG;
use axum::Router;
use std::time::Duration;
use tower_http::trace::TraceLayer;

#[tokio::main]
async fn main() {
    // Load environment variables from a .env file if present
    dotenvy::dotenv().ok();

    let _logging_guard = helpers::logging::init_logging();

    // If debug is true, restart the server on exit
    if CONFIG.debug {
        loop {
            tracing::info!("DEBUG=true: restarting server on exit");
            run_server().await;
            //INFO: wait a bit before restarting
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    } else {
        run_server().await;
    }
}

async fn run_server() {
    let app = Router::new()
        .nest("/api", routes::router())
        .fallback(helpers::not_found::handler_404)
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(&CONFIG.host).await.unwrap();
    tracing::info!(
        "bound to {} (use {} to call APIs)",
        listener.local_addr().unwrap(),
        CONFIG.host
    );
    axum::serve(listener, app).await.unwrap();
}
