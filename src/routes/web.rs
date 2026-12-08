use laravel::prelude::*;

use crate::http::handlers::reviews;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/reviews");
    route.get("/reviews", reviews::index);

    route.fallback(async || laravel::abort(404));
}
