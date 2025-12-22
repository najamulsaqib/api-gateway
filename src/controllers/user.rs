use crate::config::CONFIG;
use crate::helpers::utility;
use axum::{http::StatusCode, response::Json};
use serde_json::{Value, json};

pub async fn find_user(Json(body): Json<Value>) -> (StatusCode, Json<serde_json::Value>) {
    let url = format!("{}/finduser", CONFIG.public_user_api_base_url);

    match utility::request("POST", &url).body(body).send().await {
        Ok(data) => (StatusCode::OK, Json(data)),
        Err(_) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": "Failed to fetch coffee data", "success": false })),
        ),
    }
}
