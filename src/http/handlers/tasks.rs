use laravel::inertia::{self, Page, props};

use crate::{jira, trello};

pub async fn index() -> laravel::Result<Page> {
    let (jira, trello) = tokio::try_join!(jira::assigned(), trello::boards())?;

    Ok(inertia::render(
        "Tasks/Index",
        props! { jira => jira, trello => trello },
    ))
}
