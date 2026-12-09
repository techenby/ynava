use laravel::inertia::{self, Page, props};

use crate::{own_pull_requests, reviews};

pub async fn index() -> laravel::Result<Page> {
    let (reviews, own) = tokio::try_join!(reviews::pending(), own_pull_requests::open())?;

    Ok(inertia::render(
        "PullRequests/Index",
        props! { reviews => reviews, ownPullRequests => own },
    ))
}
