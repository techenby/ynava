use laravel::inertia::{self, Page, props};

use crate::reviews;

pub async fn index() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Reviews/Index",
        props! { reviews => reviews::pending().await? },
    ))
}
