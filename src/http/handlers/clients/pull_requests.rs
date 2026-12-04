use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::clients;
use crate::models::{Client, PullRequest, Repo, Task};

#[laravel::input]
#[validate(anyone)]
pub struct LinkTask {
    #[validate(exists(Task::id), label = "task")]
    task_id: Option<i64>,
}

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

    Ok(redirect!(clients::edit, &client))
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
