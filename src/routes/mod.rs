pub mod health;
pub mod user; // kept for future use

use axum::Router;

pub fn router() -> Router {
    Router::new().merge(health::router())
}
