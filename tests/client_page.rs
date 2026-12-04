use app::http::handlers::clients::{self, pull_requests};
use app::http::handlers::task_pull_requests;
use app::models::{Checks, Client, PullRequest, Repo, Task, TaskStage};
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
        .assert_ok()
        .assert_see("3 tasks · 0 open PRs")
        .assert_see_in_order(&[
            "In review",
            "Waiting on review",
            "In progress",
            "Being built",
            "To do",
            "Not started",
        ])
        .assert_dont_see("Already shipped");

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
        .assert_ok()
        .assert_see("1 task · 2 open PRs · <span class=\"attn\">1 needs attention</span>")
        .assert_see_in_order(&[
            "Needs attention",
            "patient-portal #1490",
            "No task linked · checks failing",
        ])
        .assert_see_in_order(&[
            "AH-214",
            "patient-portal #1482",
            "Reschedule link in reminder emails",
            "2 approvals · checks passing",
        ])
        .assert_dont_see("AH-214: Reschedule");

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
        .assert_see("Reschedule emails")
        .assert_dont_see("Billing coverage")
        .assert_dont_see("Untracked monorepo change");
    app.get(format!("{show}?status=in_progress"))
        .await
        .assert_see("Billing coverage")
        .assert_dont_see("Reschedule emails");
    app.get(format!("{show}?repo={}", portal.id))
        .await
        .assert_see("Portal change")
        .assert_dont_see("Billing coverage")
        .assert_dont_see("Untracked monorepo change");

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
        .assert_ok()
        .assert_see("design-system")
        .assert_see("Add a pull request")
        .assert_see(&format!("Delete {}", client.name));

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
        (None, TaskStage::ToDo),
    ] {
        assert_eq!(TaskStage::from_status(status), stage, "{status:?}");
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
        .assert_ok()
        .assert_see("1 task · 0 open PRs")
        .assert_see_in_order(&[
            "In review",
            "ABC-69",
            "monorepo #339",
            "Add the overview report",
            "Merged",
        ])
        .assert_dont_see("No PR yet")
        .assert_dont_see(r#"Needs attention <span class="count">"#);

    Ok(())
}
