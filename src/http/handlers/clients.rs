pub mod pull_request_imports;
pub mod pull_requests;
pub mod repos;
pub mod tasks;

use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;
use laravel_rust_tauri::Tauri;

use crate::models::{Client, PullRequest, Repo, Task};
use crate::services::desktop;

#[laravel::input(fills = Client)]
#[validate(anyone, form = "client")]
pub struct NewClient {
    #[validate(required, max_length(255), unique(Client::name))]
    name: String,
}

pub async fn index() -> laravel::Result<View> {
    let clients = Client::query()
        .with_count(Client::repos)
        .with_count(Client::tasks)
        .order_by(Client::name.asc())
        .get()
        .await?;

    Ok(view("ynava::clients.index", data! { clients }))
}

pub async fn store(Valid(input): Valid<NewClient>) -> laravel::Result<Redirect> {
    let client = create!(Client { ..input }).await?;

    Ok(redirect!(show, &client))
}

pub async fn show(mut client: Client) -> laravel::Result<View> {
    client
        .load((
            Client::repos
                .query(|repos| repos.order_by(Repo::full_name.asc()))
                .with(Repo::pull_requests.query(|pull_requests| {
                    pull_requests
                        .filter(PullRequest::task_id.is_null())
                        .order_by(PullRequest::number.asc())
                })),
            Client::tasks
                .query(|tasks| tasks.order_by(Task::id.desc()))
                .with(Task::pull_requests.with(PullRequest::repo)),
        ))
        .await?;

    let has_untracked_pull_requests = client
        .repos
        .iter()
        .any(|repo| !repo.pull_requests.is_empty());

    Ok(view(
        "ynava::clients.show",
        data! { client, has_untracked_pull_requests },
    ))
}

pub async fn destroy(client: Client, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let message = format!(
        "Delete {} with all of its repos, tasks and pull requests?",
        client.name
    );
    if !desktop::confirm(&tauri, "Delete client", &message).await? {
        return Ok(redirect!(show, &client));
    }

    client.delete().await?;

    Ok(redirect!(index))
}
