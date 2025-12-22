use crate::controllers::user;
use axum::{Router, routing::post};

pub fn router() -> Router {
    Router::new().route("/finduser", post(user::find_user))
}
