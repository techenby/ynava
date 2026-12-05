use app::http::handlers::{clients, task_seen};
use app::models::{Client, PullRequest, Repo, Task};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_change_stays_marked_until_its_task_is_seen(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    // Changed an hour ago, several syncs back.
    let task = create!(Task::factory() {
        client: &client,
        status: "In Progress",
        changed_at: laravel::now().minus(1.hours()),
        change_note: "Moved from To do",
    })
    .await?;
    let refreshed_at = task.updated_at;

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .equals("work.groups.1.tasks.0.change_note", "Moved from To do");

    app.post(route!(task_seen::store, &task)?)
        .await
        .assert_redirect();

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .equals("work.groups.1.tasks.0.change_note", None::<String>);
    // Seeing a task isn't refreshing it from Jira.
    assert_eq!(Task::find_or_fail(task.id).await?.updated_at, refreshed_at);

    Ok(())
}

#[laravel::test]
async fn a_task_that_changes_again_is_marked_again(_app: Application) -> laravel::Result<()> {
    let task = create!(Task::factory() {
        status: "In Progress",
        changed_at: laravel::now(),
        seen_at: laravel::now().minus(1.hours()),
    })
    .await?;
    assert!(task.is_unseen());

    let seen = create!(Task::factory() {
        changed_at: laravel::now().minus(1.hours()),
        seen_at: laravel::now(),
    })
    .await?;
    assert!(!seen.is_unseen());

    Ok(())
}

#[laravel::test]
async fn mark_all_seen_clears_every_change_on_the_clients_page(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task = create!(Task::factory() {
        client: &client,
        changed_at: laravel::now(),
    })
    .await?;
    let pull_request = create!(PullRequest {
        repo: &repo,
        number: 7,
        changed_at: laravel::now(),
    })
    .await?;
    let other_clients = create!(Task::factory() { changed_at: laravel::now() }).await?;

    app.post(route!(clients::seen::store, &client)?)
        .await
        .assert_redirect();

    assert!(!Task::find_or_fail(task.id).await?.is_unseen());
    assert!(
        !PullRequest::find_or_fail(pull_request.id)
            .await?
            .is_unseen()
    );
    assert!(Task::find_or_fail(other_clients.id).await?.is_unseen());

    Ok(())
}
