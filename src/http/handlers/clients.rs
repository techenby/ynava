pub mod pull_requests;
pub mod repos;
pub mod seen;
pub mod syncs;
pub mod task_previews;
pub mod tasks;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel_rust_tauri::Tauri;
use serde::Serialize;

use crate::actions::sync_client;
use crate::models::{Client, PullRequest, Repo, Task, TaskSource, TaskStage, TrelloAccount};
use crate::services::desktop;
use crate::support::sync_status::{self, SourceStatus};
use crate::support::work_list::{Filters, WorkList};

#[laravel::input(fills = Client)]
#[validate(anyone, form = "client")]
pub struct NewClient {
    #[validate(required, max_length(255), unique(Client::name))]
    name: String,
}

#[laravel::input(fills = Client)]
#[validate(anyone, form = "details")]
pub struct ClientDetails {
    #[validate(required, max_length(255), unique(Client::name, ignore = route("client")))]
    name: String,
    #[transform(uppercase)]
    #[validate(max_length(3), alpha_num)]
    initials: Option<String>,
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
    load_work(&mut client).await?;

    let filters = Filters {
        assignee: filters.assignee.filter(|assignee| !assignee.is_empty()),
        status: filters.status.filter(|status| !status.is_empty()),
        repo: filters.repo,
    };
    let work = WorkList::new(&client, &filters);
    let filter_labels = filter_labels(&client, &filters);
    let is_new = work.task_count == 0 && work.open_pull_request_count == 0;
    let sync = SyncLine::new(&client);
    let repos = repo_summaries(&client);
    let example_key = example_key(&client);
    let added = added_label(&client);
    let client = client.without_relations();

    Ok(inertia::render(
        "Clients/Show",
        props! { client, repos, work, filters, filter_labels, is_new, sync, example_key, added },
    ))
}

/// The client's Settings tab: its name and initials, repos, trackers, and deleting it.
pub async fn edit(mut client: Client) -> laravel::Result<Page> {
    load_work(&mut client).await?;

    let work = WorkList::new(&client, &Filters::default());
    let counts = Counts {
        tasks: work.task_count,
        open_pull_requests: work.open_pull_request_count,
        attention: work.attention_count,
        all_tasks: client.tasks.len(),
    };
    let repos: Vec<RepoSettings> = client
        .repos
        .iter()
        .map(|repo| {
            let (owner, name) = repo
                .full_name
                .split_once('/')
                .unwrap_or(("", &repo.full_name));
            RepoSettings {
                id: repo.id,
                full_name: repo.full_name.clone(),
                owner: owner.to_owned(),
                name: name.to_owned(),
                open_pull_requests: repo
                    .pull_requests
                    .iter()
                    .filter(|pull_request| pull_request.is_open)
                    .count(),
            }
        })
        .collect();
    let github_synced_ago = client
        .github_synced_at
        .map(|synced_at| synced_at.for_humans());
    let trackers = Trackers::new(&client, TrelloAccount::query().exists().await?);
    let rail_initials = client.rail_initials();
    let example_key = example_key(&client);
    let client = client.without_relations();

    Ok(inertia::render(
        "Clients/Edit",
        props! { client, rail_initials, counts, repos, github_synced_ago, trackers, example_key },
    ))
}

pub async fn update(
    mut client: Client,
    session: Session,
    Valid(input): Valid<ClientDetails>,
) -> laravel::Result<Redirect> {
    update!(client { ..input }).await?;

    session.flash("status", "Saved.");
    Ok(redirect!(edit, &client))
}

pub async fn destroy(client: Client, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let message = format!(
        "Delete {} with all of its repos, tasks and pull requests?",
        client.name
    );
    if !desktop::confirm(&tauri, "Delete client", &message).await? {
        return Ok(redirect!(edit, &client));
    }

    client.delete().await?;

    Ok(redirect!(index))
}

async fn load_work(client: &mut Client) -> laravel::Result<()> {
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
        .await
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

/// The line above the list saying how syncing went, source by source.
#[derive(Serialize)]
struct SyncLine {
    is_syncing: bool,
    sources: Vec<SourceStatus>,
    /// "Jira, Trello and GitHub".
    names: String,
    synced_ago: Option<String>,
}

impl SyncLine {
    fn new(client: &Client) -> Self {
        let sources = sync_status::sources(client);

        Self {
            is_syncing: client.is_syncing(),
            names: sync_status::names(&sources),
            sources,
            synced_ago: client.synced_at.map(|synced_at| synced_at.for_humans()),
        }
    }
}

#[derive(Serialize)]
struct Counts {
    tasks: usize,
    open_pull_requests: usize,
    attention: usize,
    /// Every task, done ones included, for what deleting the client removes.
    all_tasks: usize,
}

#[derive(Serialize)]
struct RepoSettings {
    id: i64,
    full_name: String,
    owner: String,
    name: String,
    open_pull_requests: usize,
}

/// Where the client's tasks come from, as Client settings summarizes it.
#[derive(Serialize)]
struct Trackers {
    jira: Tracker,
    trello: Tracker,
}

#[derive(Serialize)]
struct Tracker {
    /// "connected", "failed", "not_set_up" (Trello without a key), or "unused".
    state: &'static str,
    /// "acme.atlassian.net · project AH", or the Trello boards.
    summary: Option<String>,
    error: Option<String>,
}

impl Trackers {
    fn new(client: &Client, is_trello_set_up: bool) -> Self {
        let jira: Vec<&Task> = client
            .tasks
            .iter()
            .filter(|task| task.source == TaskSource::Jira)
            .collect();
        let trello: Vec<&Task> = client
            .tasks
            .iter()
            .filter(|task| task.source == TaskSource::Trello)
            .collect();

        let mut sites: Vec<String> = jira
            .iter()
            .filter_map(|task| task.url.as_deref())
            .filter_map(|url| url.split("//").nth(1)?.split('/').next().map(str::to_owned))
            .collect();
        sites.sort();
        sites.dedup();
        let mut projects: Vec<String> = jira
            .iter()
            .filter_map(|task| {
                task.ticket_key
                    .split_once('-')
                    .map(|(project, _)| project.to_owned())
            })
            .collect();
        projects.sort();
        projects.dedup();
        let jira_summary = (!jira.is_empty()).then(|| {
            let projects = match projects.as_slice() {
                [only] => format!("project {only}"),
                many => format!("projects {}", many.join(", ")),
            };
            match sites.is_empty() {
                true => projects,
                false => format!("{} · {projects}", sites.join(", ")),
            }
        });

        let mut boards: Vec<String> = trello
            .iter()
            .filter_map(|task| task.trello_board.clone())
            .collect();
        boards.sort();
        boards.dedup();
        let trello_summary = (!trello.is_empty()).then(|| match boards.is_empty() {
            true => format!(
                "{} card{}",
                trello.len(),
                if trello.len() == 1 { "" } else { "s" }
            ),
            false => boards.join(", "),
        });

        Self {
            jira: Tracker {
                state: match (&jira_summary, &client.jira_error) {
                    (None, _) => "unused",
                    (Some(_), Some(_)) => "failed",
                    (Some(_), None) => "connected",
                },
                summary: jira_summary,
                error: client.jira_error.clone(),
            },
            trello: Tracker {
                state: match (is_trello_set_up, &trello_summary, &client.trello_error) {
                    (false, _, _) => "not_set_up",
                    (true, None, _) => "unused",
                    (true, Some(_), Some(_)) => "failed",
                    (true, Some(_), None) => "connected",
                },
                summary: trello_summary,
                error: client.trello_error.clone(),
            },
        }
    }
}

/// A repo as the client's pages show it: "monorepo" for "acme/monorepo".
#[derive(Serialize)]
struct RepoSummary {
    id: i64,
    full_name: String,
    name: String,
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

/// The filters in words, like ["Priya Shah", "In review"], for when they match nothing.
fn filter_labels(client: &Client, filters: &Filters) -> Vec<String> {
    let status = filters.status.as_deref().map(|status| match status {
        "attention" => "No task yet".to_owned(),
        status => TaskStage::SHOWN
            .into_iter()
            .find(|stage| stage.key() == status)
            .map_or_else(|| status.to_owned(), |stage| stage.label().to_owned()),
    });
    let repo = filters
        .repo
        .and_then(|id| client.repos.iter().find(|repo| repo.id == id))
        .map(|repo| {
            repo.full_name
                .rsplit('/')
                .next()
                .unwrap_or(&repo.full_name)
                .to_owned()
        });

    [filters.assignee.clone(), status, repo]
        .into_iter()
        .flatten()
        .collect()
}

/// "Added today", "Added yesterday", or "Added 3 weeks ago".
fn added_label(client: &Client) -> Option<String> {
    let created_at = client.created_at?;
    // Both days in the computer's own time zone: the app's clock runs in UTC.
    let local = laravel::time::tz::TimeZone::system();
    let today = laravel::now()
        .timestamp()
        .to_zoned_datetime(local.clone())
        .date();
    let created = created_at.to_zoned_datetime(local).date();

    Some(if created >= today {
        "Added today".to_owned()
    } else if created >= today.yesterday().ok()? {
        "Added yesterday".to_owned()
    } else {
        format!("Added {}", created_at.for_humans())
    })
}

/// A key from the client's own Jira tasks to show as an example, like "AH-214".
fn example_key(client: &Client) -> String {
    client
        .tasks
        .iter()
        .find(|task| task.source == TaskSource::Jira)
        .map_or_else(|| "ABC-123".to_owned(), |task| task.ticket_key.clone())
}
