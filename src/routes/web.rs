use laravel::prelude::*;

use crate::http::handlers::{project_agents, projects, pull_requests};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/pull-requests");
    route.get("/pull-requests", pull_requests::index);
    route.get("/projects", projects::index);
    route.post("/projects/{project}/agents", project_agents::store);

    route.fallback(async || laravel::abort(404));
}
