use crate::config::CONFIG;
use crate::helpers::utility;
use axum::{http::StatusCode, response::Json};
use serde_json::{Value, json};

pub async fn find_user(Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
    let url = format!("{}/finduser", CONFIG.public_user_api_base_url);

    match utility::request("POST", &url).body(body).send().await {
        Ok((status, json)) => (status, Json(json)),
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": err.to_string(), "success": false })),
        ),
    }
}
