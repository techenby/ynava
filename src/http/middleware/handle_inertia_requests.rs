use laravel::inertia::{self, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::Html;

use crate::support::rail::Rail;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let session = request.session().ok();

        Ok(props! {
            rail => Rail::for_path(request.path()).await?,
            status => session.as_ref().and_then(|session| session.get::<String>("status")),
            error => session.as_ref().and_then(|session| session.get::<String>("error")),
        })
    }

    /// The root view is compiled into the app, so a packaged desktop app finds it...
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        page.view("ynava::app").render()
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
