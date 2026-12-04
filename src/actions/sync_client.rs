use std::collections::HashMap;

use laravel::model::{create, update};

use laravel::time::Timestamp;

use crate::models::{Client, PullRequest, Repo, Task, TaskSource, TaskStage};
use crate::services::github::{self, OpenPullRequest};
use crate::services::tickets::{self, TicketRef};

/// What a sync did, for the message shown after one you asked for.
#[derive(Debug, Default)]
pub struct SyncSummary {
    pub found: usize,
    pub added: usize,
    pub linked: usize,
    pub tasks_created: usize,
    pub problems: Vec<String>,
}

/// Pull every open pull request from the client's repos and refresh its unfinished tasks from Jira
/// and Trello, recording how each source went and what changed.
///
/// Each pull request is linked to the first ticket it mentions, creating that ticket's task when the
/// client doesn't have it yet; a ticket someone chose by hand is never replaced.
pub async fn sync_client(mut client: Client) -> laravel::Result<SyncSummary> {
    let started = laravel::now().timestamp();
    update!(client {
        sync_started_at: started,
        last_sync_started_at: started,
        syncing_source: "jira",
    })
    .await?;

    let mut summary = SyncSummary::default();
    let result = sync_sources(&mut client, &mut summary).await;

    update!(client {
        synced_at: laravel::now(),
        sync_started_at: None::<Timestamp>,
        syncing_source: None::<String>,
    })
    .await?;

    result.map(|()| summary)
}

async fn sync_sources(client: &mut Client, summary: &mut SyncSummary) -> laravel::Result<()> {
    for source in [TaskSource::Jira, TaskSource::Trello] {
        let name = match source {
            TaskSource::Jira => "jira",
            TaskSource::Trello => "trello",
        };
        update!(client {
            syncing_source: name
        })
        .await?;

        let Some(problems) = refresh_tasks(client, source, summary).await? else {
            continue;
        };
        let error = Some(problems.join(" ")).filter(|problems| !problems.is_empty());
        match (source, error) {
            (TaskSource::Jira, None) => {
                update!(client {
                    jira_synced_at: laravel::now(),
                    jira_error: None::<String>
                })
                .await?
            }
            (TaskSource::Jira, Some(error)) => update!(client { jira_error: error }).await?,
            (TaskSource::Trello, None) => {
                update!(client {
                    trello_synced_at: laravel::now(),
                    trello_error: None::<String>
                })
                .await?
            }
            (TaskSource::Trello, Some(error)) => {
                update!(client {
                    trello_error: error
                })
                .await?
            }
        }
    }

    update!(client {
        syncing_source: "github"
    })
    .await?;
    let before = summary.problems.len();
    pull_open_pull_requests(client, summary).await?;
    let github_problems = summary.problems[before..].join(" ");
    let github_error = Some(github_problems).filter(|problems| !problems.is_empty());
    match github_error {
        None => {
            update!(client {
                github_synced_at: laravel::now(),
                github_error: None::<String>
            })
            .await?
        }
        Some(error) => {
            update!(client {
                github_error: error
            })
            .await?
        }
    }

    Ok(())
}

/// Sync every client that's due, one after another.
pub async fn sync_stale_clients() -> laravel::Result<()> {
    for client in Client::all().await? {
        if client.needs_sync() {
            sync_client(client).await?;
        }
    }

    Ok(())
}

async fn pull_open_pull_requests(
    client: &Client,
    summary: &mut SyncSummary,
) -> laravel::Result<()> {
    let mut tasks_by_key: HashMap<String, Option<i64>> = HashMap::new();

    let repos = Repo::query()
        .filter(Repo::client_id.eq(client.id))
        .order_by(Repo::full_name.asc())
        .get()
        .await?;

    for repo in repos {
        let open = match github::open_pull_requests(&repo.full_name).await {
            Ok(open) => open,
            Err(problem) => {
                summary.problems.push(problem);
                continue;
            }
        };

        let open_numbers: Vec<i64> = open.iter().map(|pull| pull.number).collect();
        PullRequest::query()
            .filter(PullRequest::repo_id.eq(repo.id))
            .filter(PullRequest::is_open.eq(true))
            .filter(!PullRequest::number.is_in(open_numbers))
            .update()
            .is_open(false)
            .await?;

        record_how_closed_ones_ended(&repo, summary).await?;

        for pull in open {
            summary.found += 1;

            let existing = PullRequest::query()
                .filter(PullRequest::repo_id.eq(repo.id))
                .filter(PullRequest::number.eq(pull.number))
                .first()
                .await?;

            let task_id = match existing
                .as_ref()
                .and_then(|pull_request| pull_request.task_id)
            {
                Some(task_id) => Some(task_id),
                None => task_for(client, &pull, &mut tasks_by_key, summary).await?,
            };

            let (checks, approvals) = (pull.checks(), pull.approvals());
            let (changes_requested, review_requested) =
                (pull.changes_requested(), pull.review_requested());

            match existing {
                Some(mut pull_request) => {
                    if pull_request.task_id.is_none() && task_id.is_some() {
                        summary.linked += 1;
                    }
                    let (changed_at, change_note) = if pull_request.is_draft && !pull.is_draft {
                        (
                            Some(laravel::now().timestamp()),
                            Some("was Draft".to_owned()),
                        )
                    } else {
                        (pull_request.changed_at, pull_request.change_note.clone())
                    };
                    update!(pull_request {
                        branch: Some(pull.branch.clone()).filter(|branch| !branch.is_empty()),
                        changed_at: changed_at,
                        change_note: change_note,
                        title: pull.title,
                        author: pull.author,
                        task_id: task_id,
                        is_open: true,
                        is_merged: None::<bool>,
                        is_draft: pull.is_draft,
                        checks: checks,
                        approvals: approvals,
                        changes_requested: changes_requested,
                        review_requested: review_requested,
                    })
                    .await?;
                }
                None => {
                    create!(PullRequest {
                        repo: &repo,
                        number: pull.number,
                        branch: Some(pull.branch.clone()).filter(|branch| !branch.is_empty()),
                        title: pull.title,
                        author: pull.author,
                        task_id: task_id,
                        is_open: true,
                        is_merged: None::<bool>,
                        is_draft: pull.is_draft,
                        checks: checks,
                        approvals: approvals,
                        changes_requested: changes_requested,
                        review_requested: review_requested,
                    })
                    .await?;
                    summary.added += 1;
                    if task_id.is_some() {
                        summary.linked += 1;
                    }
                }
            }
        }
    }

    Ok(())
}

/// Ask GitHub, once each, whether the repo's pull requests that are no longer open were merged or
/// closed, filling in the titles of any that were added by hand.
async fn record_how_closed_ones_ended(
    repo: &Repo,
    summary: &mut SyncSummary,
) -> laravel::Result<()> {
    let unchecked = PullRequest::query()
        .filter(PullRequest::repo_id.eq(repo.id))
        .filter(PullRequest::is_open.eq(false))
        .filter(PullRequest::is_merged.is_null())
        .get()
        .await?;

    for mut pull_request in unchecked {
        match github::pull_request(&repo.full_name, pull_request.number).await {
            Ok(closed) => {
                let is_merged = closed.is_merged();
                update!(pull_request {
                    is_merged: is_merged,
                    title: closed.title,
                    author: closed.author,
                    branch: closed.branch,
                })
                .await?;
            }
            Err(problem) => summary.problems.push(problem),
        }
    }

    Ok(())
}

/// Refresh the client's unfinished tasks from one source, noting any that moved stage. `None` when
/// the client has no tasks from it; otherwise the problems, if any.
///
/// Done tasks aren't refreshed: they're hidden, and there are more of them every week...
async fn refresh_tasks(
    client: &Client,
    source: TaskSource,
    summary: &mut SyncSummary,
) -> laravel::Result<Option<Vec<String>>> {
    let tasks: Vec<Task> = Task::query()
        .filter(Task::client_id.eq(client.id))
        .filter(Task::source.eq(source))
        .get()
        .await?
        .into_iter()
        .filter(|task| task.stage() != TaskStage::Done)
        .collect();
    if tasks.is_empty() {
        return Ok(None);
    }

    let mut problems = Vec::new();
    for mut task in tasks {
        match tickets::find(&TicketRef::of(&task)).await? {
            Ok(ticket) => {
                let before = task.stage();
                let after = TaskStage::from_status(
                    ticket.status.as_deref(),
                    ticket.status_category.as_deref(),
                );
                let (changed_at, change_note) = if before == after {
                    (task.changed_at, task.change_note.clone())
                } else {
                    (
                        Some(laravel::now().timestamp()),
                        Some(format!("Moved from {}", before.label())),
                    )
                };

                update!(task {
                    title: ticket.title,
                    status: ticket.status,
                    status_category: ticket.status_category,
                    assignee: ticket.assignee,
                    assignee_avatar_url: ticket.assignee_avatar_url,
                    card_number: ticket.card_number,
                    trello_board: ticket.board,
                    url: ticket.url,
                    changed_at: changed_at,
                    change_note: change_note,
                })
                .await?;
            }
            Err(problem) => {
                summary.problems.push(problem.clone());
                problems.push(problem);
            }
        }
    }

    Ok(Some(problems))
}

/// The client's task for the first ticket the pull request mentions in its title, branch or
/// description, created from Jira or Trello if needed.
async fn task_for(
    client: &Client,
    pull: &OpenPullRequest,
    tasks_by_key: &mut HashMap<String, Option<i64>>,
    summary: &mut SyncSummary,
) -> laravel::Result<Option<i64>> {
    let mentioned = TicketRef::find_in(&pull.title)
        .into_iter()
        .chain(TicketRef::in_branch(&pull.branch))
        .chain(TicketRef::find_in(&pull.body));

    for ticket in mentioned {
        let task_id = match tasks_by_key.get(ticket.key()) {
            Some(task_id) => *task_id,
            None => {
                let task_id = find_or_create_task(client, &ticket, summary).await?;
                tasks_by_key.insert(ticket.key().to_owned(), task_id);
                task_id
            }
        };

        if task_id.is_some() {
            return Ok(task_id);
        }
    }

    Ok(None)
}

/// Text that only looks like a ticket, like "UTF-8", isn't found in Jira and is skipped...
async fn find_or_create_task(
    client: &Client,
    ticket: &TicketRef,
    summary: &mut SyncSummary,
) -> laravel::Result<Option<i64>> {
    if let Some(task) = Task::query()
        .filter(Task::ticket_key.eq(ticket.key()))
        .first()
        .await?
    {
        return Ok((task.client_id == client.id).then_some(task.id));
    }

    let Ok(ticket) = tickets::find(ticket).await? else {
        return Ok(None);
    };

    // Jira answers for a moved issue under its new key, which may already be a task...
    if let Some(task) = Task::query()
        .filter(Task::ticket_key.eq(&ticket.key))
        .first()
        .await?
    {
        return Ok((task.client_id == client.id).then_some(task.id));
    }

    let task = create!(client.tasks() {
        source: ticket.source,
        ticket_key: ticket.key,
        title: ticket.title,
        status: ticket.status,
        status_category: ticket.status_category,
        assignee: ticket.assignee,
        assignee_avatar_url: ticket.assignee_avatar_url,
        card_number: ticket.card_number,
        trello_board: ticket.board,
        url: ticket.url,
    })
    .await?;
    summary.tasks_created += 1;

    Ok(Some(task.id))
}
