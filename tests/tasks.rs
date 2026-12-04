use app::http::handlers::clients::{self, tasks};
use app::models::{Client, PullRequest, Task};
use laravel::process;
use laravel::testing::prelude::*;

const JIRA_ISSUE: &str = include_str!("fixtures/jira-issue-view.json");

#[laravel::test]
async fn adding_a_ticket_number_pulls_the_task_from_jira(app: Application) -> laravel::Result<()> {
    let processes = process::fake().with("jira issue view ABC-123 --raw", JIRA_ISSUE);
    let client = Client::factory().create().await?;

    app.post(route!(tasks::store, &client)?)
        .form([("ticket_key", "abc-123")])
        .await
        .assert_redirect_to(route!(clients::show, &client)?);

    processes.assert_ran("jira issue view ABC-123 --raw");
    app.assert_database_has(
        "tasks",
        json!({
            "client_id": client.id,
            "ticket_key": "ABC-123",
            "title": "Events: attendees can download their badge",
            "status": "In Progress",
            "assignee": null,
            "url": "https://acme.atlassian.net/browse/ABC-123",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_ticket_jira_cannot_find_is_reported_on_the_field(
    app: Application,
) -> laravel::Result<()> {
    let _processes = process::fake().with(
        "jira issue view ABC-999 --raw",
        process::result()
            .error_output("Issue does not exist\n")
            .exit_code(1),
    );
    let client = Client::factory().create().await?;

    app.post(route!(tasks::store, &client)?)
        .form([("ticket_key", "ABC-999")])
        .await
        .assert_invalid_in("task", &["ticket_key"]);

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn ticket_numbers_are_checked_before_asking_jira(app: Application) -> laravel::Result<()> {
    let processes = process::fake();
    let client = Client::factory().create().await?;

    app.post(route!(tasks::store, &client)?)
        .form([("ticket_key", "not a ticket")])
        .await
        .assert_invalid_in("task", &["ticket_key"]);

    processes.assert_nothing_ran();

    Ok(())
}

#[laravel::test]
async fn removing_a_task_moves_its_pull_requests_to_no_ticket(
    app: Application,
) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let pull_request = PullRequest::factory()
        .for_(PullRequest::task, &task)
        .create()
        .await?;

    app.delete(route!(tasks::destroy, &task)?)
        .await
        .assert_redirect();

    app.assert_model_missing(&task).await;
    app.assert_database_has(
        "pull_requests",
        json!({ "id": pull_request.id, "task_id": null }),
    )
    .await;

    Ok(())
}
