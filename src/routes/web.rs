use laravel::prelude::*;

use crate::http::handlers::{project_agents, projects, reviews};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/reviews");
    route.get("/reviews", reviews::index);
    route.get("/projects", projects::index);
    route.post("/projects/{project}/agents", project_agents::store);

    route.fallback(async || laravel::abort(404));
}
