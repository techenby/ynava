use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::clients;
use crate::models::{Client, PullRequest, Repo, Task};

#[laravel::input(fills = PullRequest)]
#[validate(anyone, form = "pull_request")]
pub struct NewPullRequest {
    #[validate(
        required,
        exists(Repo::id, filter = Repo::client_id.eq(route::<Client>("client"))),
        label = "repo"
    )]
    repo_id: i64,
    #[validate(required, min_value(1), label = "PR number")]
    number: i64,
    #[validate(
        exists(Task::id, filter = Task::client_id.eq(route::<Client>("client"))),
        label = "ticket"
    )]
    task_id: Option<i64>,
}

pub async fn store(
    client: Client,
    Valid(input): Valid<NewPullRequest>,
) -> laravel::Result<Redirect> {
    let already_added = PullRequest::query()
        .filter(PullRequest::repo_id.eq(input.repo_id))
        .filter(PullRequest::number.eq(input.number))
        .exists()
        .await?;
    if already_added {
        invalid!(number => format!("Pull request #{} is already added.", input.number));
    }

    create!(PullRequest { ..input }).await?;

    Ok(redirect!(clients::show, &client))
}

pub async fn destroy(pull_request: PullRequest) -> laravel::Result<Redirect> {
    let repo = Repo::find_or_fail(pull_request.repo_id).await?;

    pull_request.delete().await?;

    Ok(redirect!(clients::show, repo.client_id))
}
