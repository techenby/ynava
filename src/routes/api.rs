use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::review_replies;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/review-threads/{review_thread}/replies", review_replies::store);
}
