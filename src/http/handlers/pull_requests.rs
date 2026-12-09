use laravel::inertia::{self, Page, props};

use crate::{pull_requests, reviews};

pub async fn index() -> laravel::Result<Page> {
    let (reviews, own) = tokio::try_join!(reviews::pending(), pull_requests::own())?;

    Ok(inertia::render(
        "PullRequests/Index",
        props! { reviews => reviews, ownPullRequests => own },
    ))
}
