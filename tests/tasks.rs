use app::http::handlers::clients::{self, tasks};
use app::models::{Client, PullRequest, Task, TrelloAccount};
use laravel::http::client as http;
use laravel::process;
use laravel::testing::prelude::*;

const JIRA_ISSUE: &str = include_str!("fixtures/jira-issue-view.json");
const TRELLO_CARD: &str = include_str!("fixtures/trello-card.json");

#[laravel::test]
async fn adding_a_ticket_number_pulls_the_task_from_jira(app: Application) -> laravel::Result<()> {
    let processes = process::fake().with("jira issue view ABC-123 --raw", JIRA_ISSUE);
    let client = Client::factory().create().await?;

    app.post(route!(tasks::store, &client)?)
        .form([("ticket", "abc-123")])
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
        .form([("ticket", "ABC-999")])
        .await
        .assert_invalid_in("task", &["ticket"]);

    app.assert_database_empty("tasks").await;

    Ok(())
}

#[laravel::test]
async fn ticket_numbers_are_checked_before_asking_jira(app: Application) -> laravel::Result<()> {
    let processes = process::fake();
    let client = Client::factory().create().await?;

    app.post(route!(tasks::store, &client)?)
        .form([("ticket", "not a ticket")])
        .await
        .assert_invalid_in("task", &["ticket"]);

    processes.assert_nothing_ran();

    Ok(())
}

#[laravel::test]
async fn pasting_a_trello_card_link_pulls_the_task_from_trello(
    app: Application,
) -> laravel::Result<()> {
    let account = TrelloAccount::factory().create().await?;
    let trello = http::fake().with(
        "api.trello.com/1/cards/AbCd1234*",
        serde_json::from_str::<serde_json::Value>(TRELLO_CARD).unwrap(),
    );
    let client = Client::factory().create().await?;

    app.post(route!(tasks::store, &client)?)
        .form([(
            "ticket",
            "https://trello.com/c/AbCd1234/12-write-the-ynava-trello-integration",
        )])
        .await
        .assert_redirect_to(route!(clients::show, &client)?);

    trello.assert_sent(|request| {
        request
            .url()
            .contains(&format!("token={}", account.token.as_str()))
    });
    app.assert_database_has(
        "tasks",
        json!({
            "client_id": client.id,
            "source": "trello",
            "ticket_key": "AbCd1234",
            "title": "Write the ynava Trello integration",
            "status": "Doing",
            "assignee": "Andy Swick",
            "url": "https://trello.com/c/AbCd1234",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn trello_cards_need_trello_connected_in_settings(app: Application) -> laravel::Result<()> {
    let trello = http::fake();
    let client = Client::factory().create().await?;

    app.post(route!(tasks::store, &client)?)
        .from(&route!(clients::show, &client)?)
        .form([("ticket", "https://trello.com/c/AbCd1234")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("Connect Trello in Settings first.");

    trello.assert_nothing_sent();
    app.assert_database_empty("tasks").await;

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
