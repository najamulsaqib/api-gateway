use crate::config::CONFIG;
use crate::helpers::utility;
use axum::{http::StatusCode, response::Json};
use serde_json::json;

pub async fn health() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::OK,
        Json(json!({ "message": "API-GATEWAY Running Successfully", "success": true })),
    )
}

pub async fn coffee() -> (StatusCode, Json<serde_json::Value>) {
    let url = format!("{}/coffee/hot", CONFIG.public_coffee_api_base_url);
    match utility::request("GET", &url).send().await {
        Ok(data) => (StatusCode::OK, Json(data)),
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": "Failed to fetch coffee data", "success": false })),
        ),
    }
}
