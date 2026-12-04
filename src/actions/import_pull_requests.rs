use std::collections::HashMap;

use laravel::model::{create, update};

use crate::models::{Client, PullRequest, Repo, Task};
use crate::services::github::{self, OpenPullRequest};
use crate::services::tickets::{self, TicketRef};

/// What an import did, for the message shown afterwards.
#[derive(Debug, Default)]
pub struct ImportSummary {
    pub found: usize,
    pub added: usize,
    pub linked: usize,
    pub tasks_created: usize,
    pub problems: Vec<String>,
}

/// Bring in every open pull request from the client's repos, linking each to the first ticket it
/// mentions and creating that ticket's task when the client doesn't have it yet.
///
/// A ticket someone chose by hand is never replaced.
pub async fn import_pull_requests(client: &Client) -> laravel::Result<ImportSummary> {
    let mut summary = ImportSummary::default();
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
                None => task_for(client, &pull, &mut tasks_by_key, &mut summary).await?,
            };

            match existing {
                Some(mut pull_request) => {
                    if pull_request.task_id.is_none() && task_id.is_some() {
                        summary.linked += 1;
                    }
                    update!(pull_request {
                        title: pull.title,
                        author: pull.author,
                        task_id: task_id,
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

    Ok(summary)
}

/// The client's task for the first ticket the pull request mentions in its title, branch or
/// description, created from Jira or Trello if needed.
async fn task_for(
    client: &Client,
    pull: &OpenPullRequest,
    tasks_by_key: &mut HashMap<String, Option<i64>>,
    summary: &mut ImportSummary,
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
    summary: &mut ImportSummary,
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

    let task = create!(client.tasks() {
        source: ticket.source,
        ticket_key: ticket.key,
        title: ticket.title,
        status: ticket.status,
        assignee: ticket.assignee,
        url: ticket.url,
    })
    .await?;
    summary.tasks_created += 1;

    Ok(Some(task.id))
}
