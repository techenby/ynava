use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{PullRequest, Repo, Task};

#[laravel::input]
#[validate(anyone)]
pub struct LinkPullRequest {
    #[validate(required, exists(PullRequest::id), label = "pull request")]
    pull_request_id: i64,
}

/// Link one of the client's pull requests to this task.
pub async fn store(task: Task, Valid(input): Valid<LinkPullRequest>) -> laravel::Result<Redirect> {
    let mut pull_request = PullRequest::find_or_fail(input.pull_request_id).await?;
    let repo = Repo::find_or_fail(pull_request.repo_id).await?;
    if repo.client_id != task.client_id {
        invalid!(pull_request_id => "Pick one of this client's pull requests.");
    }

    update!(pull_request { task_id: task.id }).await?;

    Ok(Redirect::back())
}
