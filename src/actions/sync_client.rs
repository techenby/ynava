use std::collections::HashMap;

use laravel::model::{create, update};

use crate::models::{Client, PullRequest, Repo, Task, TaskStage};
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
/// and Trello.
///
/// Each pull request is linked to the first ticket it mentions, creating that ticket's task when the
/// client doesn't have it yet; a ticket someone chose by hand is never replaced.
pub async fn sync_client(mut client: Client) -> laravel::Result<SyncSummary> {
    update!(client {
        sync_started_at: laravel::now()
    })
    .await?;

    let mut summary = SyncSummary::default();
    let result = async {
        pull_open_pull_requests(&client, &mut summary).await?;
        refresh_tasks(&client, &mut summary).await
    }
    .await;

    update!(client {
        synced_at: laravel::now(),
        sync_started_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    result.map(|()| summary)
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
                    update!(pull_request {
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
        match github::closed_pull_request(&repo.full_name, pull_request.number).await {
            Ok(closed) => {
                let is_merged = closed.is_merged();
                update!(pull_request {
                    is_merged: is_merged,
                    title: closed.title,
                    author: closed.author,
                })
                .await?;
            }
            Err(problem) => summary.problems.push(problem),
        }
    }

    Ok(())
}

/// Done tasks aren't refreshed: they're hidden, and there are more of them every week...
async fn refresh_tasks(client: &Client, summary: &mut SyncSummary) -> laravel::Result<()> {
    let tasks = Task::query()
        .filter(Task::client_id.eq(client.id))
        .get()
        .await?;

    for mut task in tasks
        .into_iter()
        .filter(|task| task.stage() != TaskStage::Done)
    {
        match tickets::find(&TicketRef::of(&task)).await? {
            Ok(ticket) => {
                update!(task {
                    title: ticket.title,
                    status: ticket.status,
                    assignee: ticket.assignee,
                    assignee_avatar_url: ticket.assignee_avatar_url,
                    card_number: ticket.card_number,
                    url: ticket.url,
                })
                .await?;
            }
            Err(problem) => summary.problems.push(problem),
        }
    }

    Ok(())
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
        assignee: ticket.assignee,
        assignee_avatar_url: ticket.assignee_avatar_url,
        card_number: ticket.card_number,
        url: ticket.url,
    })
    .await?;
    summary.tasks_created += 1;

    Ok(Some(task.id))
}
