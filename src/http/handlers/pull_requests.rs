use laravel::inertia::{self, Page, props};

use crate::loaded::Loaded;
use crate::{pull_requests, reviews};

pub async fn index() -> Page {
    let (reviews, own) = tokio::join!(reviews::pending(), pull_requests::own());

    inertia::render(
        "PullRequests/Index",
        props! {
            reviews => Loaded::from("GitHub", reviews),
            ownPullRequests => Loaded::from("GitHub", own),
        },
    )
}
