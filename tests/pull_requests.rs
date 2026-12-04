use app::http::handlers::clients::{self, pull_requests};
use app::models::{Client, PullRequest, Repo, Task};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn pull_requests_show_under_their_task_or_as_needing_attention(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task = Task::factory().for_(Task::client, &client).create().await?;

    app.post(route!(pull_requests::store, &client)?)
        .form([
            ("repo_id", repo.id.to_string()),
            ("number", "482".into()),
            ("task_id", task.id.to_string()),
        ])
        .await
        .assert_redirect_to(route!(clients::edit, &client)?);
    app.post(route!(pull_requests::store, &client)?)
        .form([
            ("repo_id", repo.id.to_string()),
            ("number", "17".into()),
            ("task_id", String::new()),
        ])
        .await
        .assert_redirect_to(route!(clients::edit, &client)?);

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .first("work.attention", |pull_request| {
            pull_request
                .equals("number", 17)
                .equals("signal.text", "No task linked")
                .etc()
        })
        .equals("work.groups.2.label", "To do")
        .equals("work.groups.2.tasks.0.label", task.ticket_key.as_str())
        .first("work.groups.2.tasks.0.pull_requests", |pull_request| {
            pull_request
                .equals("number", 482)
                .equals("url", "https://github.com/acme/monorepo/pull/482")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn a_pull_request_cannot_use_another_clients_repo_or_task(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let other_repo = Repo::factory().create().await?;
    let other_task = Task::factory().create().await?;

    app.post(route!(pull_requests::store, &client)?)
        .form([
            ("repo_id", other_repo.id.to_string()),
            ("number", "5".into()),
            ("task_id", other_task.id.to_string()),
        ])
        .await
        .assert_invalid_in("pull_request", &["repo_id", "task_id"]);

    app.assert_database_empty("pull_requests").await;

    Ok(())
}

#[laravel::test]
async fn the_same_pull_request_cannot_be_added_twice(app: Application) -> laravel::Result<()> {
    let pull_request = PullRequest::factory().create().await?;
    let repo = Repo::find_or_fail(pull_request.repo_id).await?;

    app.post(route!(pull_requests::store, repo.client_id)?)
        .form([
            ("repo_id", repo.id.to_string()),
            ("number", pull_request.number.to_string()),
        ])
        .await
        .assert_invalid_in("pull_request", &["number"]);

    app.assert_database_count("pull_requests", 1).await;

    Ok(())
}
