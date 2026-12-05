use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{clients, settings, task_pull_requests, task_seen, task_syncs};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/clients");

    resource!(clients::{index, store, show, edit, update, destroy});
    resource!(clients::repos::{store, destroy}).shallow();
    resource!(clients::tasks::{store, destroy}).shallow();
    resource!(clients::pull_requests::{update, destroy}).shallow();
    resource!(clients::syncs::{store});
    route.post("/clients/{client}/seen", clients::seen::store);
    route.get(
        "/clients/{client}/task-preview",
        clients::task_previews::show,
    );

    route.post("/tasks/{task}/sync", task_syncs::store);
    route.post("/tasks/{task}/pull-requests", task_pull_requests::store);
    route.post("/tasks/{task}/seen", task_seen::store);

    resource!(settings::{show, update}).single();
}
