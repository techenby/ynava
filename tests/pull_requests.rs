use app::http::handlers::clients;
use app::http::handlers::task_pull_requests;
use app::models::{Checks, Client, PullRequest, Repo, Task};
use laravel::model::create;
use laravel::process;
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
    create!(PullRequest {
        repo: &repo,
        task: &task,
        number: 482
    })
    .await?;
    create!(PullRequest {
        repo: &repo,
        number: 17
    })
    .await?;

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .first("work.attention", |pull_request| {
            pull_request
                .equals("number", 17)
                .equals("signal.parts.0.text", "No task linked")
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
async fn a_pasted_link_adds_the_pull_request_and_links_it(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task = Task::factory().for_(Task::client, &client).create().await?;
    let processes = process::fake().with(
        "gh pr view 3930 --repo acme/monorepo *",
        json!({
            "state": "OPEN",
            "title": "Store insurance card images",
            "author": { "login": "alice" },
            "headRefName": "ah-221-card-images",
            "isDraft": true,
        })
        .to_string(),
    );

    app.post(route!(task_pull_requests::store, &task)?)
        .form([("url", "https://github.com/acme/monorepo/pull/3930/files")])
        .await
        .assert_redirect();

    processes.assert_ran_where(|process| {
        process
            .arguments()
            .iter()
            .any(|argument| argument == "3930")
    });
    let pull_request = PullRequest::query()
        .filter(PullRequest::repo_id.eq(repo.id))
        .filter(PullRequest::number.eq(3930))
        .first()
        .await?
        .expect("the pull request was added");
    assert_eq!(pull_request.task_id, Some(task.id));
    assert_eq!(
        pull_request.title.as_deref(),
        Some("Store insurance card images")
    );
    assert_eq!(pull_request.branch.as_deref(), Some("ah-221-card-images"));
    assert!(pull_request.is_open && pull_request.is_draft);

    Ok(())
}

#[laravel::test]
async fn a_pasted_link_to_a_known_pull_request_just_links_it(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task = Task::factory().for_(Task::client, &client).create().await?;
    let known = create!(PullRequest {
        repo: &repo,
        number: 17
    })
    .await?;
    let processes = process::fake();

    app.post(route!(task_pull_requests::store, &task)?)
        .form([("url", "github.com/Acme/Monorepo/pull/17")])
        .await
        .assert_redirect();

    processes.assert_nothing_ran();
    assert_eq!(
        PullRequest::find_or_fail(known.id).await?.task_id,
        Some(task.id)
    );

    Ok(())
}

#[laravel::test]
async fn a_pasted_link_must_be_to_one_of_the_clients_repos(
    app: Application,
) -> laravel::Result<()> {
    let task = Task::factory().create().await?;
    let processes = process::fake();

    app.post(route!(task_pull_requests::store, &task)?)
        .form([("url", "https://github.com/someone-else/app/pull/5")])
        .await
        .assert_invalid_in("link_pull_request", &["url"]);
    app.post(route!(task_pull_requests::store, &task)?)
        .form([("url", "not a link")])
        .await
        .assert_invalid_in("link_pull_request", &["url"]);

    processes.assert_nothing_ran();
    app.assert_database_empty("pull_requests").await;

    Ok(())
}

#[laravel::test]
async fn a_pull_request_cannot_be_linked_to_another_clients_task(
    app: Application,
) -> laravel::Result<()> {
    let pull_request = create!(PullRequest {
        repo: Repo::factory(),
        number: 5
    })
    .await?;
    let other_task = Task::factory().create().await?;

    app.post(route!(task_pull_requests::store, &other_task)?)
        .form([("pull_request_id", pull_request.id.to_string())])
        .await
        .assert_invalid_in("link_pull_request", &["pull_request_id"]);

    assert_eq!(
        PullRequest::find_or_fail(pull_request.id).await?.task_id,
        None
    );

    Ok(())
}

#[laravel::test]
async fn only_the_part_of_a_signal_thats_a_problem_is_marked_bad(
    _app: Application,
) -> laravel::Result<()> {
    let pull_request = create!(PullRequest {
        repo: Repo::factory(),
        task: Task::factory(),
        number: 344,
        changes_requested: true,
        checks: Checks::Passing,
    })
    .await?;

    let signal = pull_request.signal();

    assert_eq!(signal.text(), "Changes requested · Checks passing");
    assert!(signal.parts[0].is_bad);
    assert!(!signal.parts[1].is_bad);

    Ok(())
}
