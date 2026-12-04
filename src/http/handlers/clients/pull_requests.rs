use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{PullRequest, Repo, Task};

#[laravel::input]
#[validate(anyone)]
pub struct LinkTask {
    #[validate(exists(Task::id), label = "task")]
    task_id: Option<i64>,
}

/// Link a pull request to one of its client's tasks, or unlink it.
pub async fn update(
    mut pull_request: PullRequest,
    Valid(input): Valid<LinkTask>,
) -> laravel::Result<Redirect> {
    let repo = Repo::find_or_fail(pull_request.repo_id).await?;
    if let Some(task_id) = input.task_id {
        let task = Task::find_or_fail(task_id).await?;
        if task.client_id != repo.client_id {
            invalid!(task_id => "Pick one of this client's tasks.");
        }
    }

    update!(pull_request {
        task_id: input.task_id
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(pull_request: PullRequest) -> laravel::Result<Redirect> {
    pull_request.delete().await?;

    Ok(Redirect::back())
}
