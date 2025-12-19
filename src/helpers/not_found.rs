use axum::{Json, body::Body, http::Request, response::IntoResponse};
use serde_json::json;

pub async fn handler_404(request: Request<Body>) -> impl IntoResponse {
    let path = request.uri().path();
    (
        axum::http::StatusCode::NOT_FOUND,
        Json(json!({
            "message": format!("{} not found", path),
            "success": false
        })),
    )
}
