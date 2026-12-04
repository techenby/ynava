use crate::models::{Client, PullRequest, Repo};
use crate::services::tickets::TicketRef;

/// An open pull request with no task that mentions a ticket, and where.
#[derive(Debug, Clone)]
pub struct Mention {
    pub pull_request: PullRequest,
    pub repo: Repo,
    /// "Branch ah-221-card-upload" or "Title mentions AH-221".
    pub reason: String,
}

/// The client's open pull requests with no task whose branch or title mentions the ticket: the ones
/// that link to it as soon as it's added.
pub async fn untracked_mentioning(
    client: &Client,
    ticket: &TicketRef,
) -> laravel::Result<Vec<Mention>> {
    let repos = Repo::query()
        .filter(Repo::client_id.eq(client.id))
        .order_by(Repo::full_name.asc())
        .get()
        .await?;

    let mut mentions = Vec::new();
    for repo in repos {
        let open = PullRequest::query()
            .filter(PullRequest::repo_id.eq(repo.id))
            .filter(PullRequest::is_open.eq(true))
            .filter(PullRequest::task_id.is_null())
            .order_by(PullRequest::number.asc())
            .get()
            .await?;

        for pull_request in open {
            let branch = pull_request.branch.clone().unwrap_or_default();
            let reason = if TicketRef::in_branch(&branch).as_ref() == Some(ticket) {
                format!("Branch {branch}")
            } else if TicketRef::find_in(pull_request.title.as_deref().unwrap_or_default())
                .contains(ticket)
            {
                format!("Title mentions {}", ticket.key())
            } else {
                continue;
            };

            mentions.push(Mention {
                pull_request,
                repo: repo.clone(),
                reason,
            });
        }
    }

    Ok(mentions)
}
