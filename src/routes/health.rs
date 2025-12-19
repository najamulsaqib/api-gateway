use crate::controllers::health;
use axum::{Router, routing::get};

pub fn router() -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/coffee", get(health::coffee))
}
