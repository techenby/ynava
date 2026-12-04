pub mod pull_requests;
pub mod repos;
pub mod syncs;
pub mod tasks;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel_rust_tauri::Tauri;
use serde::Serialize;

use crate::actions::sync_client;
use crate::models::{Client, PullRequest, Repo, Task, TaskSource};
use crate::services::desktop;
use crate::support::work_list::{Filters, WorkList};

#[laravel::input(fills = Client)]
#[validate(anyone, form = "client")]
pub struct NewClient {
    #[validate(required, max_length(255), unique(Client::name))]
    name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let clients = Client::query()
        .with_count(Client::repos)
        .with_count(Client::tasks)
        .order_by(Client::name.asc())
        .get()
        .await?;

    Ok(inertia::render("Clients/Index", props! { clients }))
}

pub async fn store(Valid(input): Valid<NewClient>) -> laravel::Result<Redirect> {
    let client = create!(Client { ..input }).await?;

    Ok(redirect!(show, &client))
}

pub async fn show(mut client: Client, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    if client.needs_sync() {
        start_sync(&mut client).await?;
    }

    client
        .load((
            Client::repos
                .query(|repos| repos.order_by(Repo::full_name.asc()))
                .with(
                    Repo::pull_requests
                        .query(|pull_requests| pull_requests.order_by(PullRequest::number.asc())),
                ),
            Client::tasks.query(|tasks| tasks.order_by(Task::id.asc())),
        ))
        .await?;

    let filters = Filters {
        assignee: filters.assignee.filter(|assignee| !assignee.is_empty()),
        status: filters.status.filter(|status| !status.is_empty()),
        repo: filters.repo,
    };
    let work = WorkList::new(&client, &filters);
    let is_syncing = client.is_syncing();
    let sources = sources(&client);
    let example_key = client
        .tasks
        .iter()
        .find(|task| task.source == TaskSource::Jira)
        .map_or_else(|| "ABC-123".to_owned(), |task| task.ticket_key.clone());

    let repos = repo_summaries(&client);
    let synced_ago = client.synced_at.map(|synced_at| synced_at.for_humans());
    let client = client.without_relations();

    Ok(inertia::render(
        "Clients/Show",
        props! { client, repos, work, filters, is_syncing, sources, synced_ago, example_key },
    ))
}

/// The client's settings: its repos, adding a pull request by hand, and deleting it.
pub async fn edit(mut client: Client) -> laravel::Result<Page> {
    client
        .load((
            Client::repos.query(|repos| repos.order_by(Repo::full_name.asc())),
            Client::tasks.query(|tasks| tasks.order_by(Task::id.desc())),
        ))
        .await?;

    let repos = repo_summaries(&client);
    let tasks: Vec<TaskSummary> = client
        .tasks
        .iter()
        .map(|task| TaskSummary {
            id: task.id,
            label: task.label(),
        })
        .collect();
    let client = client.without_relations();

    Ok(inertia::render(
        "Clients/Edit",
        props! { client, repos, tasks },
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

/// Sync in the background, so the page shows at once and fills in when the sync is done.
async fn start_sync(client: &mut Client) -> laravel::Result<()> {
    update!(client {
        sync_started_at: laravel::now()
    })
    .await?;

    let syncing = client.clone();
    laravel::task::background(async move { sync_client(syncing).await.map(|_| ()) })?;

    Ok(())
}

/// "Jira, Trello and GitHub": where the client's tasks and pull requests come from.
fn sources(client: &Client) -> String {
    let mut sources = Vec::new();
    if client
        .tasks
        .iter()
        .any(|task| task.source == TaskSource::Jira)
    {
        sources.push("Jira");
    }
    if client
        .tasks
        .iter()
        .any(|task| task.source == TaskSource::Trello)
    {
        sources.push("Trello");
    }
    if !client.repos.is_empty() {
        sources.push("GitHub");
    }

    match sources.as_slice() {
        [] => "Jira, Trello and GitHub".to_owned(),
        [only] => (*only).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// A repo as the client's pages show it: "monorepo" for "acme/monorepo".
#[derive(Serialize)]
struct RepoSummary {
    id: i64,
    full_name: String,
    name: String,
}

#[derive(Serialize)]
struct TaskSummary {
    id: i64,
    label: String,
}

fn repo_summaries(client: &Client) -> Vec<RepoSummary> {
    client
        .repos
        .iter()
        .map(|repo| RepoSummary {
            id: repo.id,
            name: repo
                .full_name
                .rsplit('/')
                .next()
                .unwrap_or(&repo.full_name)
                .to_owned(),
            full_name: repo.full_name.clone(),
        })
        .collect()
}
