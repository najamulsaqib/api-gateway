use crate::config::CONFIG;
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
    match reqwest::get(&url).await {
        Ok(response) => {
            if response.status().is_success() {
                match response.json::<serde_json::Value>().await {
                    Ok(data) => (StatusCode::OK, Json(data)),
                    Err(_) => (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": "Failed to parse response", "success": false })),
                    ),
                }
            } else {
                (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({ "error": "Upstream API error", "success": false })),
                )
            }
        }
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": "Failed to fetch coffee data", "success": false })),
        ),
    }
}
