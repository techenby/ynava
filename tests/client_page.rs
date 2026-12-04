use app::http::handlers::clients::{self, pull_requests};
use app::http::handlers::task_pull_requests;
use app::models::{Checks, Client, PullRequest, Repo, Task, TaskSource, TaskStage};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tasks_are_grouped_by_stage_and_done_tasks_are_hidden(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    for (title, status) in [
        ("Waiting on review", "In Review"),
        ("Being built", "Doing"),
        ("Not started", "Backlog"),
        ("Already shipped", "Done"),
    ] {
        create!(Task::factory() { client: &client, title, status }).await?;
    }

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .component("Clients/Show")
        .equals("work.task_count", 3)
        .equals("work.open_pull_request_count", 0)
        .equals("work.groups.0.label", "In review")
        .equals("work.groups.0.tasks.0.title", "Waiting on review")
        .equals("work.groups.1.label", "In progress")
        .equals("work.groups.1.tasks.0.title", "Being built")
        .equals("work.groups.2.label", "To do")
        .equals("work.groups.2.tasks.0.title", "Not started")
        .has_count("work.groups", 3)
        .has_count("work.groups.2.tasks", 1);

    Ok(())
}

#[laravel::test]
async fn pull_requests_show_their_review_state_under_their_task(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/patient-portal"
    })
    .await?;
    let task =
        create!(Task::factory() { client: &client, ticket_key: "AH-214", status: "In Review" })
            .await?;
    create!(PullRequest {
        repo: &repo,
        task: &task,
        number: 1482,
        title: "AH-214: Reschedule link in reminder emails",
        approvals: 2,
        checks: Checks::Passing,
    })
    .await?;
    create!(PullRequest {
        repo: &repo,
        number: 1490,
        title: "Upgrade to Laravel 13.2",
        checks: Checks::Failing
    })
    .await?;

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .equals("work.task_count", 1)
        .equals("work.open_pull_request_count", 2)
        .equals("work.attention_count", 1)
        .first("work.attention", |pull_request| {
            pull_request
                .equals("repo_name", "patient-portal")
                .equals("number", 1490)
                .equals("signal.parts.0.text", "No task linked")
                .equals("signal.parts.0.is_bad", false)
                .equals("signal.parts.1.text", "Checks failing")
                .equals("signal.parts.1.is_bad", true)
                .etc()
        })
        .first("work.groups.0.tasks.0.pull_requests", |pull_request| {
            pull_request
                .equals("number", 1482)
                .equals("title", "Reschedule link in reminder emails")
                .equals("signal.parts.0.text", "2 approvals")
                .equals("signal.parts.1.text", "Checks passing")
                .equals("url", "https://github.com/acme/patient-portal/pull/1482")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn closed_pull_requests_with_no_task_leave_the_page(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    create!(PullRequest {
        repo: &repo,
        number: 77,
        title: "Merged already",
        is_open: false
    })
    .await?;

    app.get(route!(clients::show, &client)?)
        .await
        .assert_ok()
        .assert_dont_see("Merged already");

    Ok(())
}

#[laravel::test]
async fn the_filters_narrow_the_list(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let monorepo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let portal = create!(Repo {
        client: &client,
        full_name: "acme/patient-portal"
    })
    .await?;
    let priya = create!(Task::factory() { client: &client, title: "Reschedule emails", status: "In Review", assignee: "Priya Natarajan" }).await?;
    create!(Task::factory() { client: &client, title: "Billing coverage", status: "Doing", assignee: "Marcus Chen" }).await?;
    create!(PullRequest {
        repo: &portal,
        task: &priya,
        number: 1,
        title: "Portal change"
    })
    .await?;
    create!(PullRequest {
        repo: &monorepo,
        number: 2,
        title: "Untracked monorepo change"
    })
    .await?;

    let show = route!(clients::show, &client)?;

    app.get(format!("{show}?assignee=Priya+Natarajan"))
        .await
        .assert_inertia()
        .equals("filters.assignee", "Priya Natarajan")
        .has_count("work.attention", 0)
        .equals("work.groups.0.tasks.0.title", "Reschedule emails")
        .has_count("work.groups.1.tasks", 0);
    app.get(format!("{show}?status=in_progress"))
        .await
        .assert_inertia()
        .has_count("work.groups", 1)
        .equals("work.groups.0.tasks.0.title", "Billing coverage");
    app.get(format!("{show}?repo={}", portal.id))
        .await
        .assert_inertia()
        .has_count("work.attention", 0)
        .first("work.groups.0.tasks.0.pull_requests", |pull_request| {
            pull_request.equals("title", "Portal change").etc()
        })
        .has_count("work.groups.1.tasks", 0);

    Ok(())
}

#[laravel::test]
async fn client_settings_has_the_repos_and_deleting(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    create!(Repo {
        client: &client,
        full_name: "acme/design-system"
    })
    .await?;

    app.get(route!(clients::edit, &client)?)
        .await
        .assert_inertia()
        .component("Clients/Edit")
        .equals("client.name", client.name.as_str())
        .first("repos", |repo| {
            repo.equals("name", "design-system")
                .equals("full_name", "acme/design-system")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn a_pull_request_can_be_linked_to_a_task_from_either_side(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task = Task::factory().for_(Task::client, &client).create().await?;
    let first = create!(PullRequest {
        repo: &repo,
        number: 1
    })
    .await?;
    let second = create!(PullRequest {
        repo: &repo,
        number: 2
    })
    .await?;
    let show = route!(clients::show, &client)?;

    app.patch(route!(pull_requests::update, &first)?)
        .from(&show)
        .form([("task_id", task.id.to_string())])
        .await
        .assert_redirect_to(&show);
    app.post(route!(task_pull_requests::store, &task)?)
        .from(&show)
        .form([("pull_request_id", second.id.to_string())])
        .await
        .assert_redirect_to(&show);

    assert_eq!(
        PullRequest::find_or_fail(first.id).await?.task_id,
        Some(task.id)
    );
    assert_eq!(
        PullRequest::find_or_fail(second.id).await?.task_id,
        Some(task.id)
    );

    Ok(())
}

#[laravel::test]
async fn a_pull_request_cannot_be_linked_to_another_clients_task(
    app: Application,
) -> laravel::Result<()> {
    let repo = Repo::factory().create().await?;
    let pull_request = create!(PullRequest {
        repo: &repo,
        number: 1
    })
    .await?;
    let other_task = Task::factory().create().await?;

    app.patch(route!(pull_requests::update, &pull_request)?)
        .form([("task_id", other_task.id.to_string())])
        .await
        .assert_invalid(&["task_id"]);

    assert_eq!(
        PullRequest::find_or_fail(pull_request.id).await?.task_id,
        None
    );

    Ok(())
}

#[test]
fn statuses_map_to_stages() {
    for (status, stage) in [
        (Some("In Review"), TaskStage::InReview),
        (Some("BA Review"), TaskStage::InReview),
        (Some("QA"), TaskStage::InReview),
        (Some("Doing"), TaskStage::InProgress),
        (Some("In Progress"), TaskStage::InProgress),
        (Some("Done"), TaskStage::Done),
        (Some("Closed"), TaskStage::Done),
        (Some("Backlog"), TaskStage::ToDo),
        (Some("Ready for Deployment"), TaskStage::Done),
        (Some("Awaiting Release"), TaskStage::Done),
        (None, TaskStage::ToDo),
    ] {
        assert_eq!(TaskStage::from_status(status, None), stage, "{status:?}");
    }
}

#[test]
fn jiras_status_category_places_statuses_the_names_dont() {
    for (status, category, stage) in [
        ("Blocked", "indeterminate", TaskStage::InProgress),
        ("Won't Do", "done", TaskStage::Done),
        ("Selected for Development", "new", TaskStage::ToDo),
        // A name that's clear wins over the category.
        ("BA Review", "indeterminate", TaskStage::InReview),
        ("Ready for Deployment", "indeterminate", TaskStage::Done),
    ] {
        assert_eq!(
            TaskStage::from_status(Some(status), Some(category)),
            stage,
            "{status}"
        );
    }
}

#[laravel::test]
async fn merged_pull_requests_stay_under_a_task_that_isnt_done(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task =
        create!(Task::factory() { client: &client, ticket_key: "ABC-69", status: "BA Review" })
            .await?;
    create!(PullRequest {
        repo: &repo,
        task: &task,
        number: 339,
        title: "ABC-69: Add the overview report",
        is_open: false,
        is_merged: true,
    })
    .await?;

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .equals("work.task_count", 1)
        .equals("work.open_pull_request_count", 0)
        .has_count("work.attention", 0)
        .equals("work.groups.0.label", "In review")
        .first("work.groups.0.tasks.0.pull_requests", |pull_request| {
            pull_request
                .equals("number", 339)
                .equals("title", "Add the overview report")
                .equals("state", "merged")
                .equals("signal.parts.0.text", "Merged")
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn client_settings_saves_the_name_and_initials(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;

    app.put(route!(clients::update, &client)?)
        .form([("name", "Acme Health"), ("initials", "ahc")])
        .await
        .assert_redirect_to(route!(clients::edit, &client)?);

    let client = Client::find_or_fail(client.id).await?;
    assert_eq!(client.name, "Acme Health");
    assert_eq!(client.rail_initials(), "AHC");

    Ok(())
}

#[laravel::test]
async fn client_settings_initials_are_short(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;

    app.put(route!(clients::update, &client)?)
        .form([("name", "Acme Health"), ("initials", "TOOLONG")])
        .await
        .assert_invalid_in("details", &["initials"]);

    Ok(())
}

#[laravel::test]
async fn client_settings_summarizes_repos_trackers_and_what_deleting_removes(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme-health/monorepo"
    })
    .await?;
    create!(PullRequest {
        repo: &repo,
        number: 1
    })
    .await?;
    create!(PullRequest {
        repo: &repo,
        number: 2,
        is_open: false
    })
    .await?;
    create!(Task::factory() {
        client: &client,
        ticket_key: "AH-214",
        url: "https://acme-health.atlassian.net/browse/AH-214",
    })
    .await?;
    create!(Task::factory() { client: &client, ticket_key: "AH-198", status: "Done" }).await?;

    app.get(route!(clients::edit, &client)?)
        .await
        .assert_inertia()
        .equals("counts.all_tasks", 2)
        .equals("counts.tasks", 1)
        .first("repos", |repo| {
            repo.equals("owner", "acme-health")
                .equals("name", "monorepo")
                .equals("open_pull_requests", 1)
                .etc()
        })
        .equals("trackers.jira.state", "connected")
        .equals(
            "trackers.jira.summary",
            "acme-health.atlassian.net · project AH",
        )
        .equals("trackers.trello.state", "not_set_up");

    Ok(())
}

#[laravel::test]
async fn the_sync_line_reports_each_source(app: Application) -> laravel::Result<()> {
    let client = create!(Client::factory() { trello_error: "connection refused" }).await?;
    create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    create!(Task::factory() { client: &client, source: TaskSource::Trello, ticket_key: "AbCd1234" }).await?;

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .equals("sync.names", "Trello and GitHub")
        .equals("sync.sources.0.name", "GitHub")
        .equals("sync.sources.0.state", "synced")
        .equals("sync.sources.1.name", "Trello")
        .equals("sync.sources.1.state", "failed")
        .equals("work.groups.2.tasks.0.as_of", "Not synced yet");

    Ok(())
}

#[laravel::test]
async fn a_new_client_gets_the_setup_steps(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;

    app.get(route!(clients::show, &client)?)
        .await
        .assert_inertia()
        .equals("is_new", true)
        .equals("added", "Added today");

    Ok(())
}

#[laravel::test]
async fn filters_that_match_nothing_are_named(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    create!(Task::factory() { client: &client, status: "To Do" }).await?;

    app.get(format!(
        "{}?assignee=Priya+Shah&status=in_review",
        route!(clients::show, &client)?
    ))
    .await
    .assert_inertia()
    .equals("is_new", false)
    .equals("work.is_empty", true)
    .equals("filter_labels", json!(["Priya Shah", "In review"]));

    Ok(())
}
