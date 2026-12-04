use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{PullRequest, Repo, Task};
use crate::services::github;

/// One of the client's pull requests, or a pasted GitHub link to one.
#[laravel::input]
#[validate(anyone, form = "link_pull_request")]
pub struct LinkPullRequest {
    #[validate(exists(PullRequest::id), label = "pull request")]
    pull_request_id: Option<i64>,
    #[validate(max_length(500), label = "PR link")]
    url: Option<String>,
}

/// Link one of the client's pull requests to this task.
pub async fn store(task: Task, Valid(input): Valid<LinkPullRequest>) -> laravel::Result<Redirect> {
    let mut pull_request = match (input.pull_request_id, input.url.as_deref()) {
        (Some(id), _) => {
            let pull_request = PullRequest::find_or_fail(id).await?;
            let repo = Repo::find_or_fail(pull_request.repo_id).await?;
            if repo.client_id != task.client_id {
                invalid!(pull_request_id => "Pick one of this client's pull requests.");
            }
            pull_request
        }
        (None, Some(url)) => from_link(&task, url).await?,
        (None, None) => invalid!(url => "Pick a pull request, or paste a link to one."),
    };

    update!(pull_request { task_id: task.id }).await?;

    Ok(Redirect::back())
}

/// The pull request a link like github.com/acme/monorepo/pull/3930 points to, fetched from GitHub
/// if ynava doesn't have it yet. Its repo has to be one of the task's client's.
async fn from_link(task: &Task, url: &str) -> laravel::Result<PullRequest> {
    let Some((full_name, number)) = parse_link(url) else {
        invalid!(url => "Paste a link like github.com/owner/repo/pull/123.");
    };

    let repos = Repo::query()
        .filter(Repo::client_id.eq(task.client_id))
        .get()
        .await?;
    let Some(repo) = repos
        .into_iter()
        .find(|repo| repo.full_name.eq_ignore_ascii_case(&full_name))
    else {
        invalid!(url => format!("{full_name} isn't one of this client's repos. Add it in Settings first."));
    };

    if let Some(pull_request) = PullRequest::query()
        .filter(PullRequest::repo_id.eq(repo.id))
        .filter(PullRequest::number.eq(number))
        .first()
        .await?
    {
        return Ok(pull_request);
    }

    let details = match github::pull_request(&repo.full_name, number).await {
        Ok(details) => details,
        Err(message) => invalid!(url => message),
    };

    create!(PullRequest {
        repo: &repo,
        number: number,
        title: details.title.clone(),
        author: details.author.clone(),
        branch: details.branch.clone(),
        is_open: details.is_open(),
        is_merged: (!details.is_open()).then(|| details.is_merged()),
        is_draft: details.is_draft,
    })
    .await
}

/// ("acme/monorepo", 3930) from "https://github.com/acme/monorepo/pull/3930/files".
fn parse_link(url: &str) -> Option<(String, i64)> {
    let path = url.trim().split_once("github.com/")?.1;
    let mut parts = path.split(['/', '?', '#']);
    let (owner, name, kind, number) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);

    (kind == "pull" && !owner.is_empty() && !name.is_empty())
        .then(|| {
            number
                .parse()
                .ok()
                .map(|number| (format!("{owner}/{name}"), number))
        })
        .flatten()
}
