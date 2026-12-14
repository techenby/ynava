use laravel::prelude::*;

use crate::http::handlers::{
    follow_ups, home, project_agents, projects, pull_requests, review_threads, sent_threads, task_agents, tasks,
    thread_resolutions, viewed_files,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::index);
    route.get("/pull-requests", pull_requests::index);
    route.get("/pull-requests/{owner}/{repo}/{number}", pull_requests::show);
    route.post("/pull-requests/{owner}/{repo}/{number}/threads", review_threads::store);
    route.post(
        "/pull-requests/{owner}/{repo}/{number}/sent-threads",
        sent_threads::store,
    );
    route.post(
        "/pull-requests/{owner}/{repo}/{number}/viewed-files",
        viewed_files::store,
    );
    route.delete("/viewed-files/{viewed_file}", viewed_files::destroy);
    route.patch("/review-threads/{review_thread}", review_threads::update);
    route.delete("/review-threads/{review_thread}", review_threads::destroy);
    route.post("/review-threads/{review_thread}/follow-ups", follow_ups::store);
    route.delete("/follow-ups/{review_reply}", follow_ups::destroy);
    route.post("/review-threads/{review_thread}/resolution", thread_resolutions::store);
    route.delete(
        "/review-threads/{review_thread}/resolution",
        thread_resolutions::destroy,
    );
    route.get("/tasks", tasks::index);
    route.post("/tasks/{task}/agents", task_agents::store);
    route.get("/projects", projects::index);
    route.post("/projects/{project}/agents", project_agents::store);

    route.fallback(async || laravel::abort(404));
}
