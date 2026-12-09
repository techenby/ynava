use laravel::prelude::*;

use crate::http::handlers::{project_agents, projects, pull_requests, task_agents, tasks};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/pull-requests");
    route.get("/pull-requests", pull_requests::index);
    route.get("/tasks", tasks::index);
    route.post("/tasks/{task}/agents", task_agents::store);
    route.get("/projects", projects::index);
    route.post("/projects/{project}/agents", project_agents::store);

    route.fallback(async || laravel::abort(404));
}
