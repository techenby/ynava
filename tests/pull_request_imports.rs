use app::http::handlers::clients::{self, pull_request_imports};
use app::models::{Client, PullRequest, Repo, Task};
use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

const GH_PR_LIST: &str = include_str!("fixtures/gh-pr-list.json");

fn jira_issue(key: &str, title: &str) -> String {
    json!({
        "self": "https://acme.atlassian.net/rest/api/2/issue/10200",
        "key": key,
        "fields": { "summary": title, "status": { "name": "To Do" }, "assignee": null },
    })
    .to_string()
}

#[laravel::test]
async fn open_pull_requests_are_pulled_in_and_matched_to_tickets(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let badge = create!(Task::factory() { client: &client, ticket_key: "ABC-123" }).await?;
    let processes = process::fake()
        .with("gh pr list --repo acme/monorepo *", GH_PR_LIST)
        .with(
            "jira issue view ABC-200 --raw",
            jira_issue("ABC-200", "Speaker bios on the agenda"),
        )
        .with(
            "jira issue view UTF-8 --raw",
            process::result()
                .error_output("Issue does not exist")
                .exit_code(1),
        );

    app.post(route!(pull_request_imports::store, &client)?)
        .await
        .assert_redirect_to(route!(clients::show, &client)?)
        .assert_session_has(
            "status",
            "Found 4 open pull requests: 4 new, 3 linked to a ticket, 1 new task from their tickets.",
        );

    let speaker_bios = Task::query()
        .filter(Task::ticket_key.eq("ABC-200"))
        .first()
        .await?
        .expect("ABC-200 was created");
    assert_eq!(speaker_bios.client_id, client.id);
    assert_eq!(speaker_bios.title, "Speaker bios on the agenda");

    let task_of = async |number: i64| -> laravel::Result<Option<i64>> {
        let pull_request = PullRequest::query()
            .filter(PullRequest::repo_id.eq(repo.id))
            .filter(PullRequest::number.eq(number))
            .first()
            .await?
            .expect("the pull request was added");
        Ok(pull_request.task_id)
    };
    assert_eq!(task_of(482).await?, Some(badge.id), "the key in the title");
    assert_eq!(
        task_of(483).await?,
        Some(speaker_bios.id),
        "the key the branch starts with"
    );
    assert_eq!(task_of(484).await?, None, "UTF-8 isn't a ticket");
    assert_eq!(
        task_of(17).await?,
        Some(badge.id),
        "the key in the description"
    );

    app.assert_database_has("pull_requests", json!({ "number": 482, "title": "ABC-123: Attendees can download their badge", "author": "alice" }))
        .await;
    processes.assert_ran_times("jira issue view UTF-8 --raw", 1);

    Ok(())
}

#[laravel::test]
async fn a_ticket_chosen_by_hand_is_kept(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    create!(Task::factory() { client: &client, ticket_key: "ABC-123" }).await?;
    let chosen = Task::factory().for_(Task::client, &client).create().await?;
    let pull_request = create!(PullRequest {
        repo: &repo,
        number: 482,
        task: &chosen
    })
    .await?;
    let _processes = process::fake().with("gh pr list --repo acme/monorepo *", GH_PR_LIST);

    app.post(route!(pull_request_imports::store, &client)?)
        .await
        .assert_redirect();

    let pull_request = PullRequest::find_or_fail(pull_request.id).await?;
    assert_eq!(pull_request.task_id, Some(chosen.id));
    assert_eq!(
        pull_request.title.as_deref(),
        Some("ABC-123: Attendees can download their badge")
    );

    Ok(())
}

#[laravel::test]
async fn a_repo_github_cannot_list_is_reported(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    create!(Repo {
        client: &client,
        full_name: "acme/private-thing"
    })
    .await?;
    let _processes = process::fake().with(
        "gh pr list --repo acme/private-thing *",
        process::result()
            .error_output("GraphQL: Could not resolve to a Repository")
            .exit_code(1),
    );

    app.post(route!(pull_request_imports::store, &client)?)
        .await
        .assert_redirect()
        .assert_session_where("error", |error: String| {
            error.contains("acme/private-thing")
        });

    app.assert_database_empty("pull_requests").await;

    Ok(())
}
