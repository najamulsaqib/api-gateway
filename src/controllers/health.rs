use crate::config::CONFIG;
use crate::helpers::utility;
use axum::{http::StatusCode, response::Json};
use serde_json::{Value, json};

pub async fn health() -> (StatusCode, Json<Value>) {
    (
        StatusCode::OK,
        Json(json!({ "message": "API-GATEWAY Running Successfully", "success": true })),
    )
}

pub async fn coffee() -> (StatusCode, Json<Value>) {
    let url = format!("{}/coffee/hot", CONFIG.public_coffee_api_base_url);
    match utility::request("GET", &url).send().await {
        Ok((status, json)) => (status, Json(json)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": err.to_string(), "success": false })),
        ),
    }
}
