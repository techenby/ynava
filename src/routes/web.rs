use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{clients, settings, task_syncs};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/clients");

    resource!(clients::{index, store, show, destroy});
    resource!(clients::repos::{store, destroy}).shallow();
    resource!(clients::tasks::{store, destroy}).shallow();
    resource!(clients::pull_requests::{store, destroy}).shallow();
    resource!(clients::pull_request_imports::{store});

    route.post("/tasks/{task}/sync", task_syncs::store);

    resource!(settings::{show, update}).single();
}
